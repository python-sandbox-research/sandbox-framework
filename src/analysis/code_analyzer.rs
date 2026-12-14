use crate::analysis::analysis_result::AnalysisResult;
use crate::analysis::analyzer::Analyzer;
use crate::code::source_code::SourceCode;
use crate::error::Error;

/// Returns a configured result; source-code analysis is not implemented yet.
#[derive(Default)]
pub struct CodeAnalyzer {
    pub analysis: AnalysisResult,
}

impl Analyzer for CodeAnalyzer {
    async fn analyze(&self, _code: &SourceCode) -> Result<AnalysisResult, Error> {
        Ok(self.analysis.clone())
    }
}
