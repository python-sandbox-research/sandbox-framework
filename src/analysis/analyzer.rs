use crate::analysis::analysis_result::AnalysisResult;
use crate::code::source_code::SourceCode;
use crate::error::Error;

pub trait Analyzer: Send + Sync {
    /// Return a partial report with gaps for unsupported reachable operations.
    /// Invalid source or a failure to produce a report is an error.
    fn analyze(
        &self,
        code: &SourceCode,
    ) -> impl Future<Output = Result<AnalysisResult, Error>> + Send;
}
