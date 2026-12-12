use std::path::PathBuf;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Severity {
    Error,
    Warning,
    Note,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Diagnostic {
    pub file: PathBuf,
    pub line: usize,
    pub column: Option<usize>,
    pub severity: Severity,
    pub message: String,
}

pub fn parse_gcc_clang_line(line: &str) -> Option<Diagnostic> {
    let (location_and_severity, message) = line.rsplit_once(": ")?;
    let (location, severity) = location_and_severity.rsplit_once(": ")?;
    let severity = match severity {
        "error" | "fatal error" => Severity::Error,
        "warning" => Severity::Warning,
        "note" => Severity::Note,
        _ => return None,
    };

    let (before_last, last) = location.rsplit_once(':')?;
    let last = last.parse::<usize>().ok()?;
    let (file, line_number, column) = if let Some((file, line)) = before_last.rsplit_once(':') {
        if let Ok(line_number) = line.parse::<usize>() {
            (file, line_number, Some(last))
        } else {
            (before_last, last, None)
        }
    } else {
        (before_last, last, None)
    };

    if file.is_empty() || line_number == 0 || column == Some(0) {
        return None;
    }

    Some(Diagnostic {
        file: PathBuf::from(file),
        line: line_number,
        column,
        severity,
        message: message.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_gcc_and_clang_location_formats() {
        let diagnostic =
            parse_gcc_clang_line("src/core.c:12:4: warning: unused value [-Wunused-value]")
                .unwrap();
        assert_eq!(diagnostic.file, PathBuf::from("src/core.c"));
        assert_eq!(diagnostic.line, 12);
        assert_eq!(diagnostic.column, Some(4));
        assert_eq!(diagnostic.severity, Severity::Warning);
        assert_eq!(diagnostic.message, "unused value [-Wunused-value]");

        let diagnostic =
            parse_gcc_clang_line("C:\\work\\core.c:7: error: invalid declaration").unwrap();
        assert_eq!(diagnostic.file, PathBuf::from("C:\\work\\core.c"));
        assert_eq!(diagnostic.line, 7);
        assert_eq!(diagnostic.column, None);
        assert_eq!(diagnostic.severity, Severity::Error);
    }

    #[test]
    fn ignores_non_diagnostics_and_invalid_locations() {
        assert!(parse_gcc_clang_line("compiler: starting").is_none());
        assert!(parse_gcc_clang_line("core.c:0:2: error: invalid").is_none());
    }
}
