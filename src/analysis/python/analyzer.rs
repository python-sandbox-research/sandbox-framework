use super::parser::parse_module;
use crate::analysis::analysis_gap::{AnalysisGap, GapKind};
use crate::analysis::analysis_result::AnalysisResult;
use crate::analysis::analyzer::Analyzer;
use crate::analysis::diagnostic::Diagnostic;
use crate::code::source_code::SourceCode;
use crate::error::Error;
use ruff_python_ast::AnyNodeRef;
use ruff_text_size::Ranged;

#[derive(Default)]
pub struct PythonAnalyzer;

impl Analyzer for PythonAnalyzer {
    async fn analyze(&self, code: &SourceCode) -> Result<AnalysisResult, Error> {
        let module = parse_module(code)?;
        let mut report = AnalysisResult::default();
        if let Some(statement) = module.body.iter().find(|stmt| !stmt.is_pass_stmt()) {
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
