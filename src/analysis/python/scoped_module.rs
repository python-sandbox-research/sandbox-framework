use ruff_db::parsed::ParsedModuleRef;
use ty_python_core::SemanticIndex;

pub struct ScopedModule<'db> {
    pub parsed: ParsedModuleRef,
    pub scopes: &'db SemanticIndex<'db>,
}
