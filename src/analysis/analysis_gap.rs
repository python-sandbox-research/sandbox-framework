use super::diagnostic::Diagnostic;

/// A reachable effect the analyzer could not account for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnalysisGap {
    pub kind: GapKind,
    pub diagnostic: Diagnostic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum GapKind {
    UnsupportedSyntax,
    NativeImport,
    NativeCall,
    MissingSource,
    DynamicKey,
    UnresolvedCall,
    BudgetExceeded,
}
