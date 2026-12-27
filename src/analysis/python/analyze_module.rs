use super::database::PythonDatabase;
use super::parse_error::PythonParseError;
use super::scoped_module::ScopedModule;
use super::syntax_diagnostic::syntax_diagnostic;
use super::syntax_error::syntax_error;
use crate::error::Error;
use ruff_db::files::File;
use ruff_db::parsed::parsed_module;
use ruff_python_ast::PythonVersion;
use std::panic::{catch_unwind, resume_unwind};
use ty_python_core::program::ProgramSettings;
use ty_python_core::{Program, semantic_index};

const LEXER_SIZE_PANIC: &str = "Lexer only supports files with a size up to 4GB";

pub fn analyze_module<'db>(
    db: &'db PythonDatabase,
    file: File,
    version: PythonVersion,
) -> Result<ScopedModule<'db>, Error> {
    let mut settings = ProgramSettings::empty(ty_vendored::file_system());
    settings.python_version.version = version;
    let file = Program::from_settings(db, &settings).program_file(db, file);
    let parsed = match catch_unwind(|| parsed_module(db, file.python_file(db)).load(db)) {
        Ok(parsed) => parsed,
        Err(panic) if panic.downcast_ref::<&str>() == Some(&LEXER_SIZE_PANIC) => {
            return Err(PythonParseError::SourceTooLarge.into());
        }
        Err(panic) => resume_unwind(panic),
    };
    if parsed.has_syntax_errors() {
        let errors = parsed
            .errors()
            .iter()
            .map(|error| syntax_diagnostic(error.error.to_string(), error.location));
        let unsupported = parsed
            .unsupported_syntax_errors()
            .iter()
            .map(|error| syntax_diagnostic(error.to_string(), error.range));
        return Err(syntax_error(errors.chain(unsupported).collect()).into());
    }

    let module = ScopedModule {
        parsed,
        scopes: semantic_index(db, file),
    };
    let errors = module.scopes.semantic_syntax_errors();
    if !errors.is_empty() {
        let diagnostics = errors
            .iter()
            .map(|error| syntax_diagnostic(error.to_string(), error.range))
            .collect();
        return Err(syntax_error(diagnostics).into());
    }
    Ok(module)
}

#[cfg(test)]
mod tests {
    use super::{File, PythonDatabase, PythonVersion, analyze_module};
    use ruff_python_ast::ExprContext;
    use ruff_text_size::Ranged;
    use ty_python_core::FileScopeId;

    fn load(text: &str) -> (PythonDatabase, File) {
        let mut db = PythonDatabase::default();
        let file = db.load(text).unwrap();
        (db, file)
    }

    #[test]
    fn reloading_the_same_file_replaces_previous_bindings() {
        let (mut db, file) = load("price = 1");
        let first = analyze_module(&db, file, PythonVersion::PY313).unwrap();
        let scope = FileScopeId::global();
        assert!(
            first
                .scopes
                .place_table(scope)
                .symbol_by_name("price")
                .is_some()
        );

        let updated = db.load("total = 2").unwrap();
        assert_eq!(updated, file);
        let second = analyze_module(&db, updated, PythonVersion::PY313).unwrap();
        let table = second.scopes.place_table(scope);
        assert!(table.symbol_by_name("price").is_none());
        assert!(table.symbol_by_name("total").unwrap().is_bound());
    }

    #[test]
    fn module_names_keep_their_contexts_and_bindings_across_unicode_offsets() {
        let text = "цена = order[\"price\"]\ntotal = цена";
        let (db, file) = load(text);
        let module = analyze_module(&db, file, PythonVersion::PY313).unwrap();
        let body = module.parsed.suite();
        let assignment = body[0].as_assign_stmt().unwrap();
        let target = assignment.targets[0].as_name_expr().unwrap();
        let lookup = assignment.value.as_subscript_expr().unwrap();
        let object = lookup.value.as_name_expr().unwrap();

        assert_eq!(target.ctx, ExprContext::Store);
        assert_eq!(&text[target.range], "цена");
        assert_eq!(object.ctx, ExprContext::Load);
        assert_eq!(&text[object.range], "order");
        assert_eq!(&text[lookup.range], "order[\"price\"]");

        let table = module.scopes.place_table(FileScopeId::global());
        let order = table.symbol_by_name("order").unwrap();
        assert!(order.is_used() && !order.is_bound());
        let read = body[1].as_assign_stmt().unwrap().value.as_ref();
        let usage = module.scopes.expression_place_use(read.into()).unwrap();
        let binding = module
            .scopes
            .use_def_map(&db, usage.scope)
            .bindings_at_use(usage.use_id)
            .single_unconstrained_binding()
            .unwrap();
        assert_eq!(
            binding.focus_range(&db, &module.parsed).range(),
            target.range
        );
    }

    #[test]
    fn a_read_after_a_branch_has_both_reaching_assignments() {
        let text = "if promo:\n    price = 1\nelse:\n    price = 2\ntotal = price";
        let (db, file) = load(text);
        let module = analyze_module(&db, file, PythonVersion::PY313).unwrap();
        let read = module.parsed.suite()[1]
            .as_assign_stmt()
            .unwrap()
            .value
            .as_ref();
        let usage = module.scopes.expression_place_use(read.into()).unwrap();
        let mut offsets: Vec<_> = module
            .scopes
            .use_def_map(&db, usage.scope)
            .bindings_at_use(usage.use_id)
            .map(|row| {
                row.binding
                    .definition()
                    .unwrap()
                    .focus_range(&db, &module.parsed)
                    .start()
                    .to_usize()
            })
            .collect();
        offsets.sort_unstable();
        assert_eq!(
            offsets,
            [
                text.find("price = 1").unwrap(),
                text.find("price = 2").unwrap()
            ]
        );
    }

    #[test]
    fn a_later_assignment_makes_an_earlier_read_local_but_unbound() {
        let (db, file) = load("price = 1\ndef f():\n    before = price\n    price = 2");
        let module = analyze_module(&db, file, PythonVersion::PY313).unwrap();
        let function = module.parsed.suite()[1].as_function_def_stmt().unwrap();
        let read = function.body[0].as_assign_stmt().unwrap().value.as_ref();
        let usage = module.scopes.expression_place_use(read.into()).unwrap();
        let price = usage.place.as_symbol().unwrap();
        assert!(
            !module
                .scopes
                .symbol_resolves_to_global_scope(price, usage.scope)
        );
        assert!(
            module
                .scopes
                .use_def_map(&db, usage.scope)
                .bindings_at_use(usage.use_id)
                .is_unbound()
        );
    }

    #[test]
    fn nested_functions_respect_closures_declarations_and_class_boundaries() {
        let (db, file) = load(
            r#"
def outer(price):
    def capture():
        return price
    def update():
        nonlocal price
        price = 2
    def read_global():
        global price
        return price
class Order:
    price = 1
    def method(self):
        return price
"#,
        );
        let module = analyze_module(&db, file, PythonVersion::PY313).unwrap();
        let scopes = module.scopes;
        let scope = |name| {
            scopes
                .scope_ids()
                .find(|scope| scope.name(&db, &module.parsed) == name)
                .unwrap()
                .file_scope_id(&db)
        };
        let price = |name| {
            scopes
                .place_table(scope(name))
                .symbol_by_name("price")
                .unwrap()
        };
        let global = |name| {
            let id = scope(name);
            let symbol = scopes.place_table(id).symbol_id("price").unwrap();
            scopes.symbol_resolves_to_global_scope(symbol, id)
        };
        assert!(price("outer").is_local());
        assert!(!price("capture").is_local() && !global("capture"));
        assert!(price("update").is_nonlocal() && !global("update"));
        assert!(price("read_global").is_global() && global("read_global"));
        assert!(price("Order").is_local() && global("method"));
    }

    #[test]
    fn lambda_defaults_and_comprehension_iterables_use_the_enclosing_scope() {
        let (db, file) = load("f = lambda x=x: [x for x in x]");
        let module = analyze_module(&db, file, PythonVersion::PY313).unwrap();
        let assign = module.parsed.suite()[0].as_assign_stmt().unwrap();
        let lambda = assign.value.as_lambda_expr().unwrap();
        let default = lambda.parameters.as_ref().unwrap().args[0]
            .default()
            .unwrap();
        let list = lambda.body.as_list_comp_expr().unwrap();
        let scope = |expr| module.scopes.expression_scope_id(expr);
        assert!(scope(default).is_global());
        let iter = scope(&list.generators[0].iter);
        let element = scope(&list.elt);
        assert!(!iter.is_global());
        assert_eq!(module.scopes.parent_scope_id(element), Some(iter));
    }

    #[test]
    fn import_binds_only_the_alias_in_its_scope() {
        let (db, file) = load("import math as m\nresult = m.sqrt(value)");
        let module = analyze_module(&db, file, PythonVersion::PY313).unwrap();
        let table = module.scopes.place_table(FileScopeId::global());
        let alias = table.symbol_by_name("m").unwrap();
        assert!(alias.is_bound() && alias.is_used());
        assert!(table.symbol_by_name("math").is_none());
        assert!(table.symbol_by_name("sqrt").is_none());
    }
}
