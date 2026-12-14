use crate::analysis::analysis_result::AnalysisResult;
use crate::error::Error;
use crate::execution::execution_job::ExecutionJob;
use crate::port_future::PortFuture;

pub trait Analyzer: Send + Sync {
    fn analyze<'a>(
        &'a self,
        job: &'a ExecutionJob,
    ) -> PortFuture<'a, Result<AnalysisResult, Error>>;
}
