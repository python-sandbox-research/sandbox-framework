use crate::analysis::analysis_result::AnalysisResult;
use crate::code::source_code::SourceCode;
use crate::error::Error;

pub trait Analyzer: Send + Sync {
    fn analyze(
        &self,
        code: &SourceCode,
    ) -> impl Future<Output = Result<AnalysisResult, Error>> + Send;
}
