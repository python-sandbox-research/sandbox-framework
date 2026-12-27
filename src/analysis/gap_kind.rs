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
