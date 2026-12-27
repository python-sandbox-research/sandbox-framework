use super::diagnostic::Diagnostic;
pub use super::gap_kind::GapKind;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnalysisGap {
    pub kind: GapKind,
    pub diagnostic: Diagnostic,
}
