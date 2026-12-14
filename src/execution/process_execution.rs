use crate::analysis::analyzer::Analyzer;
use crate::error::Error;
use crate::execution::execution_job::ExecutionJob;
use crate::execution::executor::Executor;
use crate::execution::processed_execution::ProcessedExecution;
use crate::session::session_context::SessionContext;
use crate::session::session_controller::SessionController;

pub struct ProcessExecution {
    analyzer: Box<dyn Analyzer>,
    controller: Box<dyn SessionController>,
    executor: Box<dyn Executor>,
}

impl ProcessExecution {
    pub fn new(
        analyzer: Box<dyn Analyzer>,
        controller: Box<dyn SessionController>,
        executor: Box<dyn Executor>,
    ) -> Self {
        Self {
            analyzer,
            controller,
            executor,
        }
    }

    pub async fn execute(
        &self,
        job: &ExecutionJob,
        session: &SessionContext,
    ) -> Result<ProcessedExecution, Error> {
        let analysis = self.analyzer.analyze(job).await?;
        let plan = self.controller.prepare(session, &analysis)?;
        let result = self
            .executor
            .execute(job, &plan, self.controller.as_ref())
            .await?;
        let changes = self.controller.validate_result(session, &plan, &result)?;
        let state = self.controller.apply_changes(session, changes)?;
        Ok(ProcessedExecution {
            outcome: result.outcome,
            state,
        })
    }
}
