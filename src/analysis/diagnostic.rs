use std::ops::Range;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Diagnostic {
    pub message: String,
    pub module: Option<String>,
    pub span: Option<Range<usize>>,
    pub call_chain: Vec<String>,
}
