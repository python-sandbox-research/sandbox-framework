use super::parse_error::PythonParseError;
use crate::analysis::diagnostic::Diagnostic;

pub fn syntax_error(mut diagnostics: Vec<Diagnostic>) -> PythonParseError {
    diagnostics.sort_by_key(|item| item.span.as_ref().map(|span| span.start));
    PythonParseError::Syntax(diagnostics)
}
