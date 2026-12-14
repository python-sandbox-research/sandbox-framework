use crate::analysis::analysis_result::AnalysisResult;
use crate::analysis::analyzer::Analyzer;
use crate::error::Error;
use crate::execution::execution_job::ExecutionJob;
use crate::port_future::PortFuture;

/// Returns a configured result; source-code analysis is not implemented yet.
#[derive(Default)]
pub struct CodeAnalyzer {
    pub analysis: AnalysisResult,
}

impl Analyzer for CodeAnalyzer {
    fn analyze<'a>(
        &'a self,
        job: &'a ExecutionJob,
    ) -> PortFuture<'a, Result<AnalysisResult, Error>> {
        Box::pin(async move {
            println!("Mock analysis: execution={}", job.id);
            Ok(self.analysis.clone())
        })
    }
}
