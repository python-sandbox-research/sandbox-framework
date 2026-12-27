use crate::analysis::diagnostic::Diagnostic;
use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum PythonParseError {
    UnsupportedLanguage(String),
    UnsupportedVersion(String),
    SourceTooLarge,
    Syntax(Vec<Diagnostic>),
}

impl fmt::Display for PythonParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedLanguage(language) => write!(f, "Expected python, got {language:?}"),
            Self::UnsupportedVersion(version) => {
                write!(f, "Unsupported Python version {version:?}")
            }
            Self::SourceTooLarge => f.write_str("Python source exceeds Ruff's 32-bit byte offsets"),
            Self::Syntax(errors) => {
                f.write_str("Invalid Python syntax")?;
                if let Some(first) = errors.first() {
                    if let Some(span) = &first.span {
                        write!(f, " at bytes {span:?}")?;
                    }
                    write!(f, ": {}", first.message)?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for PythonParseError {}
