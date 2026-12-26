use crate::analysis::diagnostic::Diagnostic;
use crate::code::source_code::SourceCode;
use ruff_python_ast::{ModModule, PythonVersion};
use ruff_python_parser::{Mode, ParseOptions, parse_unchecked};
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

pub fn parse_module(code: &SourceCode) -> Result<ModModule, PythonParseError> {
    if code.language != "python" {
        return Err(PythonParseError::UnsupportedLanguage(code.language.clone()));
    }
    let version = match code.version.as_str() {
        "3.11" => PythonVersion::PY311,
        "3.12" => PythonVersion::PY312,
        "3.13" => PythonVersion::PY313,
        "3.14" => PythonVersion::PY314,
        "3.15" => PythonVersion::PY315,
        _ => return Err(PythonParseError::UnsupportedVersion(code.version.clone())),
    };
    if u32::try_from(code.text.len()).is_err() {
        return Err(PythonParseError::SourceTooLarge);
    }

    let options = ParseOptions::from(Mode::Module).with_target_version(version);
    let parsed = parse_unchecked(&code.text, options);
    if parsed.has_syntax_errors() {
        let mut diagnostics: Vec<_> = parsed
            // collect not-version-dependent syntax errors
            .errors()
            .iter()
            .map(|error| Diagnostic {
                message: error.error.to_string(),
                span: Some(error.location.into()),
                ..Default::default()
            })
            // collect version-dependent syntax errors
            .chain(
                parsed
                    .unsupported_syntax_errors()
                    .iter()
                    .map(|error| Diagnostic {
                        message: error.to_string(),
                        span: Some(error.range.into()),
                        ..Default::default()
                    }),
            )
            .collect();
        // we need the chronological order of errors
        diagnostics.sort_by_key(|item| item.span.as_ref().map(|span| span.start));
        return Err(PythonParseError::Syntax(diagnostics));
    }
    Ok(parsed
        .into_syntax()
        .module()
        .expect("Ruff module mode returns a module"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ruff_python_ast::ExprContext;

    #[test]
    fn module_preserves_assignment_contexts_and_source_ranges() {
        let code = SourceCode {
            language: "python".into(),
            version: "3.13".into(),
            text: "цена = order[\"price\"]\n".into(),
        };
        let module = parse_module(&code).unwrap();
        let assignment = module.body[0].as_assign_stmt().unwrap();
        let target = assignment.targets[0].as_name_expr().unwrap();
        let lookup = assignment.value.as_subscript_expr().unwrap();
        let object = lookup.value.as_name_expr().unwrap();

        assert_eq!(target.ctx, ExprContext::Store);
        assert_eq!(&code.text[target.range], "цена");
        assert_eq!(object.ctx, ExprContext::Load);
        assert_eq!(&code.text[object.range], "order");
        assert_eq!(&code.text[lookup.range], "order[\"price\"]");
    }
}
