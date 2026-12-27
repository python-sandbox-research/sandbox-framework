use crate::analysis::diagnostic::Diagnostic;
use ruff_text_size::TextRange;

pub fn syntax_diagnostic(message: String, range: TextRange) -> Diagnostic {
    Diagnostic {
        message,
        span: Some(range.into()),
        ..Default::default()
    }
}
