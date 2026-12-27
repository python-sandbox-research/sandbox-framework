use super::analyze_module::analyze_module;
use super::database::PythonDatabase;
use super::python_version::python_version;
use crate::analysis::analysis_gap::{AnalysisGap, GapKind};
use crate::analysis::analysis_result::AnalysisResult;
use crate::analysis::analyzer::Analyzer;
use crate::analysis::diagnostic::Diagnostic;
use crate::code::source_code::SourceCode;
use crate::error::Error;
use ruff_python_ast::AnyNodeRef;
use ruff_text_size::Ranged;
use std::sync::Mutex;

#[derive(Default)]
pub struct PythonAnalyzer {
    db: Mutex<PythonDatabase>,
}

impl Analyzer for PythonAnalyzer {
    async fn analyze(&self, code: &SourceCode) -> Result<AnalysisResult, Error> {
        let version = python_version(&code.language, &code.version)?;
        let mut db = self
            .db
            .lock()
            .map_err(|_| "Python analyzer database lock poisoned")?;
        let file = db.load(&code.text)?;
        let module = analyze_module(&db, file, version)?;
        let mut report = AnalysisResult::default();
        if let Some(statement) = module
            .parsed
            .suite()
            .iter()
            .find(|stmt| !stmt.is_pass_stmt())
        {
            let kind = AnyNodeRef::from(statement).kind();
            report.gaps.push(AnalysisGap {
                kind: GapKind::UnsupportedSyntax,
                diagnostic: Diagnostic {
                    message: format!("Resource analysis is not implemented for {kind:?}"),
                    span: Some(statement.range().into()),
                    ..Default::default()
                },
            });
        }
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::PythonAnalyzer;
    use crate::analysis::analysis_gap::GapKind;
    use crate::analysis::analysis_result::AnalysisResult;
    use crate::analysis::analyzer::Analyzer;
    use crate::analysis::python::PythonParseError;
    use crate::code::source_code::SourceCode;

    fn source(text: &str, version: &str) -> SourceCode {
        SourceCode {
            text: text.into(),
            language: "python".into(),
            version: version.into(),
        }
    }

    #[tokio::test]
    async fn empty_and_pass_only_modules_have_no_effects() {
        let analyzer = PythonAnalyzer::default();
        for version in ["3.11", "3.12", "3.13", "3.14", "3.15"] {
            for text in ["", "# комментарий\n", "pass; pass\n"] {
                let report = analyzer.analyze(&source(text, version)).await.unwrap();
                assert_eq!(report, AnalysisResult::default());
            }
        }
    }

    #[tokio::test]
    async fn version_specific_syntax_is_checked_before_analysis() {
        let analyzer = PythonAnalyzer::default();
        for (text, older, supported) in [
            ("type Price = int", "3.11", "3.12"),
            ("message = t'price {price}'", "3.13", "3.14"),
        ] {
            let err = analyzer.analyze(&source(text, older)).await.unwrap_err();
            let PythonParseError::Syntax(diagnostics) = err.downcast_ref().unwrap() else {
                panic!("expected a syntax error for Python {older}");
            };
            assert!(diagnostics[0].span.is_some());
            assert!(diagnostics[0].message.contains(older));

            let report = analyzer.analyze(&source(text, supported)).await.unwrap();
            assert!(!report.is_complete());
        }
    }

    #[tokio::test]
    async fn syntax_errors_across_the_module_take_precedence_over_analysis_gaps() {
        let code = source("type Price = int\nцена = )\n", "3.11");
        let err = PythonAnalyzer::default().analyze(&code).await.unwrap_err();
        let PythonParseError::Syntax(errors) = err.downcast_ref().unwrap() else {
            panic!("expected syntax diagnostics");
        };
        assert!(errors.len() >= 2);
        assert!(errors[0].message.contains("3.11"));
        let offset = code.text.find(')').unwrap();
        assert!(errors.iter().any(|e| e.span == Some(offset..offset + 1)));
    }

    #[tokio::test]
    async fn missing_nonlocal_binding_reports_the_declaration_byte_range() {
        let code = source("def расчёт():\n    nonlocal цена\n", "3.13");
        let err = PythonAnalyzer::default().analyze(&code).await.unwrap_err();
        let PythonParseError::Syntax(errors) = err.downcast_ref().unwrap() else {
            panic!("expected a missing nonlocal binding");
        };
        let span = errors[0].span.clone().unwrap();
        assert_eq!(&code.text[span], "nonlocal цена");
    }

    #[tokio::test]
    async fn a_valid_statement_without_an_effect_model_keeps_its_byte_range() {
        let code = source("# пример\npass\nцена = order[\"price\"]\n", "3.13");
        let report = PythonAnalyzer::default().analyze(&code).await.unwrap();
        assert!(!report.is_complete());
        let gap = &report.gaps[0];
        assert_eq!(gap.kind, GapKind::UnsupportedSyntax);
        let span = gap.diagnostic.span.clone().unwrap();
        assert_eq!(&code.text[span], "цена = order[\"price\"]");
    }
}
