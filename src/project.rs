use std::{
    fs, io,
    path::{Path, PathBuf},
};

const IGNORED_DIRECTORIES: &[&str] = &[".git", "build", "node_modules", "target"];
const C_SOURCE_EXTENSIONS: &[&str] = &["c", "cc", "cpp", "h", "hh", "hpp"];

pub struct Project {
    root: PathBuf,
    source_files: Vec<PathBuf>,
}

impl Project {
    pub fn open(root: impl AsRef<Path>) -> io::Result<Self> {
        let root = root.as_ref().canonicalize()?;
        if !root.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::NotADirectory,
                "project path is not a directory",
            ));
        }

        let mut source_files = Vec::new();
        collect_c_sources(&root, &root, &mut source_files)?;
        source_files.sort();

        Ok(Self { root, source_files })
    }

    pub fn source_files(&self) -> &[PathBuf] {
        &self.source_files
    }

    pub fn read_source(&self, relative_path: &Path) -> io::Result<String> {
        if !self.source_files.iter().any(|path| path == relative_path) {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "file is not part of this project's C source list",
            ));
        }

        fs::read_to_string(self.root.join(relative_path))
    }
}

fn collect_c_sources(root: &Path, directory: &Path, output: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let path = entry.path();

        if file_type.is_dir() {
            if IGNORED_DIRECTORIES
                .iter()
                .any(|ignored| entry.file_name() == *ignored)
            {
                continue;
            }
            collect_c_sources(root, &path, output)?;
        } else if file_type.is_file()
            && path
                .extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| C_SOURCE_EXTENSIONS.contains(&extension))
        {
            let relative_path = path
                .strip_prefix(root)
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.to_string()))?;
            output.push(relative_path.to_path_buf());
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    fn temporary_project() -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after the Unix epoch")
            .as_nanos();
        std::env::temp_dir().join(format!("cforge-project-{}-{nonce}", std::process::id()))
    }

    #[test]
    fn discovers_c_sources_and_headers_but_skips_build_directories() {
        let root = temporary_project();
        fs::create_dir_all(root.join("src/nested")).unwrap();
        fs::create_dir_all(root.join("target/generated")).unwrap();
        fs::write(root.join("src/main.c"), "int main(void) { return 0; }\n").unwrap();
        fs::write(root.join("src/nested/api.h"), "int api(void);\n").unwrap();
        fs::write(root.join("src/readme.txt"), "not C\n").unwrap();
        fs::write(root.join("target/generated/build.c"), "ignored\n").unwrap();

        let project = Project::open(&root).unwrap();
        assert_eq!(
            project.source_files(),
            &[
                PathBuf::from("src/main.c"),
                PathBuf::from("src/nested/api.h")
            ]
        );
        assert_eq!(
            project.read_source(Path::new("src/main.c")).unwrap(),
            "int main(void) { return 0; }\n"
        );
        assert!(project.read_source(Path::new("../outside.c")).is_err());

        fs::remove_dir_all(root).unwrap();
    }
}
