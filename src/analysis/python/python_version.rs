use super::parse_error::PythonParseError;
use ruff_python_ast::PythonVersion;

pub fn python_version(language: &str, version: &str) -> Result<PythonVersion, PythonParseError> {
    if language != "python" {
        return Err(PythonParseError::UnsupportedLanguage(language.into()));
    }
    match version {
        "3.11" => Ok(PythonVersion::PY311),
        "3.12" => Ok(PythonVersion::PY312),
        "3.13" => Ok(PythonVersion::PY313),
        "3.14" => Ok(PythonVersion::PY314),
        "3.15" => Ok(PythonVersion::PY315),
        _ => Err(PythonParseError::UnsupportedVersion(version.into())),
    }
}

#[cfg(test)]
mod tests {
    use super::{PythonParseError, python_version};

    #[test]
    fn unknown_language_or_version_cannot_use_a_fallback_grammar() {
        assert_eq!(
            python_version("javascript", "3.13"),
            Err(PythonParseError::UnsupportedLanguage("javascript".into()))
        );
        for version in ["", "3", "3.10", "3.13.1", "3.16"] {
            assert_eq!(
                python_version("python", version),
                Err(PythonParseError::UnsupportedVersion(version.into()))
            );
        }
    }
}
