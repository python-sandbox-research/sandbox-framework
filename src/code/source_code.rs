#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceCode {
    pub text: String,
    pub language: String,
    pub version: String,
}
