use std::ops::Range;

/// Explains a finding in the original source, including calls across modules.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Diagnostic {
    pub message: String,
    /// None denotes the submitted source.
    pub module: Option<String>,
    /// Half-open UTF-8 byte range in the module, if a location is known.
    pub span: Option<Range<usize>>,
    /// Outermost caller first.
    pub call_chain: Vec<String>,
}
