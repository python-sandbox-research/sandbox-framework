use crate::analysis::analysis_result::AnalysisResult;
use crate::analysis::analyzer::Analyzer;
use crate::code::source_code::SourceCode;
use crate::error::Error;

/// Test double that returns the supplied report for any source, including gaps.
#[derive(Default)]
pub struct CodeAnalyzer {
    pub analysis: AnalysisResult,
}

impl Analyzer for CodeAnalyzer {
    async fn analyze(&self, _code: &SourceCode) -> Result<AnalysisResult, Error> {
        Ok(self.analysis.clone())
    }
}
