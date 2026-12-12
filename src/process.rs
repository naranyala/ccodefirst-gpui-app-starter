use std::{
    ffi::OsString,
    io::{self, Read},
    path::PathBuf,
    process::{Child, Command, ExitStatus, Stdio},
    sync::mpsc::{self, Receiver, Sender, TryRecvError},
    thread,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OutputStream {
    Stdout,
    Stderr,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutputChunk {
    pub stream: OutputStream,
    pub text: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProcessSnapshot {
    pub stdout: String,
    pub stderr: String,
    pub new_output: Vec<OutputChunk>,
    pub exit_code: Option<i32>,
    pub success: Option<bool>,
    pub finished: bool,
    pub read_errors: Vec<String>,
}

#[derive(Default)]
pub struct CommandSpec {
    program: OsString,
    args: Vec<OsString>,
    current_dir: Option<PathBuf>,
    environment: Vec<(OsString, OsString)>,
}

impl CommandSpec {
    pub fn new(program: impl Into<OsString>) -> Self {
        Self {
            program: program.into(),
            ..Self::default()
        }
    }

    pub fn arg(mut self, argument: impl Into<OsString>) -> Self {
        self.args.push(argument.into());
        self
    }

    pub fn args<I, S>(mut self, arguments: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<OsString>,
    {
        self.args.extend(arguments.into_iter().map(Into::into));
        self
    }

    pub fn current_dir(mut self, path: impl Into<PathBuf>) -> Self {
        self.current_dir = Some(path.into());
        self
    }

    pub fn env(mut self, key: impl Into<OsString>, value: impl Into<OsString>) -> Self {
        self.environment.push((key.into(), value.into()));
        self
    }
}

enum ReaderEvent {
    Data(OutputStream, Vec<u8>),
    Closed(OutputStream),
    Error(OutputStream, String),
}

pub struct RunningProcess {
    child: Child,
    receiver: Receiver<ReaderEvent>,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    exit_status: Option<ExitStatus>,
    stdout_closed: bool,
    stderr_closed: bool,
    read_errors: Vec<String>,
    readers: Vec<thread::JoinHandle<()>>,
}

impl RunningProcess {
    pub fn spawn(spec: CommandSpec) -> io::Result<Self> {
        let mut command = Command::new(spec.program);
        command
            .args(spec.args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(current_dir) = spec.current_dir {
            command.current_dir(current_dir);
        }
        command.envs(spec.environment);

        let mut child = command.spawn()?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| io::Error::other("stdout pipe was not created"))?;
        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| io::Error::other("stderr pipe was not created"))?;
        let (sender, receiver) = mpsc::channel();
        let stdout_reader = spawn_reader(stdout, OutputStream::Stdout, sender.clone());
        let stderr_reader = spawn_reader(stderr, OutputStream::Stderr, sender);

        Ok(Self {
            child,
            receiver,
            stdout: Vec::new(),
            stderr: Vec::new(),
            exit_status: None,
            stdout_closed: false,
            stderr_closed: false,
            read_errors: Vec::new(),
            readers: vec![stdout_reader, stderr_reader],
        })
    }

    pub fn poll(&mut self) -> io::Result<ProcessSnapshot> {
        let mut new_output = Vec::new();
        self.drain_events(&mut new_output);
        if self.exit_status.is_none() {
            self.exit_status = self.child.try_wait()?;
        }
        self.drain_events(&mut new_output);

        let finished = self.exit_status.is_some() && self.stdout_closed && self.stderr_closed;
        if finished {
            for reader in self.readers.drain(..) {
                reader
                    .join()
                    .map_err(|_| io::Error::other("process output reader panicked"))?;
            }
        }

        Ok(ProcessSnapshot {
            stdout: String::from_utf8_lossy(&self.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&self.stderr).into_owned(),
            new_output,
            exit_code: self.exit_status.as_ref().and_then(ExitStatus::code),
            success: self.exit_status.as_ref().map(ExitStatus::success),
            finished,
            read_errors: self.read_errors.clone(),
        })
    }

    pub fn terminate(&mut self) -> io::Result<()> {
        if self.exit_status.is_none() {
            match self.child.kill() {
                Ok(()) => self.exit_status = Some(self.child.wait()?),
                Err(error) if error.kind() == io::ErrorKind::InvalidInput => {
                    self.exit_status = self.child.try_wait()?;
                }
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    fn drain_events(&mut self, new_output: &mut Vec<OutputChunk>) {
        loop {
            match self.receiver.try_recv() {
                Ok(ReaderEvent::Data(stream, bytes)) => {
                    let target = match stream {
                        OutputStream::Stdout => &mut self.stdout,
                        OutputStream::Stderr => &mut self.stderr,
                    };
                    target.extend_from_slice(&bytes);
                    new_output.push(OutputChunk {
                        stream,
                        text: String::from_utf8_lossy(&bytes).into_owned(),
                    });
                }
                Ok(ReaderEvent::Closed(stream)) => match stream {
                    OutputStream::Stdout => self.stdout_closed = true,
                    OutputStream::Stderr => self.stderr_closed = true,
                },
                Ok(ReaderEvent::Error(stream, error)) => {
                    self.read_errors.push(format!("{stream:?}: {error}"));
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.stdout_closed = true;
                    self.stderr_closed = true;
                    break;
                }
            }
        }
    }
}

impl Drop for RunningProcess {
    fn drop(&mut self) {
        if self.exit_status.is_none() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
        for reader in self.readers.drain(..) {
            let _ = reader.join();
        }
    }
}

fn spawn_reader<R>(
    mut reader: R,
    stream: OutputStream,
    sender: Sender<ReaderEvent>,
) -> thread::JoinHandle<()>
where
    R: Read + Send + 'static,
{
    thread::spawn(move || {
        let mut buffer = [0; 4096];
        loop {
            match reader.read(&mut buffer) {
                Ok(0) => break,
                Ok(size) => {
                    if sender
                        .send(ReaderEvent::Data(stream, buffer[..size].to_vec()))
                        .is_err()
                    {
                        return;
                    }
                }
                Err(error) => {
                    let _ = sender.send(ReaderEvent::Error(stream, error.to_string()));
                    break;
                }
            }
        }
        let _ = sender.send(ReaderEvent::Closed(stream));
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[cfg(unix)]
    fn echo_command() -> CommandSpec {
        CommandSpec::new("sh").args(["-c", "printf 'native build ok'; printf 'warning' >&2"])
    }

    #[cfg(windows)]
    fn echo_command() -> CommandSpec {
        CommandSpec::new("cmd").args(["/C", "echo native build ok"])
    }

    #[cfg(unix)]
    fn long_running_command() -> CommandSpec {
        CommandSpec::new("sleep").arg("30")
    }

    #[test]
    fn streams_output_and_reports_exit_status() {
        let mut process = RunningProcess::spawn(echo_command()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut output_chunks = Vec::new();

        loop {
            let snapshot = process.poll().unwrap();
            output_chunks.extend(snapshot.new_output.iter().cloned());
            if snapshot.finished {
                assert!(snapshot.success.unwrap());
                assert!(snapshot.stdout.contains("native build ok"));
                #[cfg(unix)]
                assert!(snapshot.stderr.contains("warning"));
                assert!(output_chunks.iter().any(|chunk| {
                    chunk.stream == OutputStream::Stdout && chunk.text.contains("native build ok")
                }));
                break;
            }

            assert!(Instant::now() < deadline, "child process did not finish");
            thread::sleep(Duration::from_millis(10));
        }
    }

    #[cfg(unix)]
    #[test]
    fn terminates_a_running_child() {
        let mut process = RunningProcess::spawn(long_running_command()).unwrap();
        process.terminate().unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);

        loop {
            let snapshot = process.poll().unwrap();
            if snapshot.finished {
                assert_eq!(snapshot.success, Some(false));
                break;
            }

            assert!(Instant::now() < deadline, "child process did not stop");
            thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn reports_spawn_errors() {
        let result = RunningProcess::spawn(CommandSpec::new("cforge-command-that-does-not-exist"));
        assert!(result.is_err());
    }
}
