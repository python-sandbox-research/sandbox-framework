use crate::analysis::analyzer::Analyzer;
use crate::error::Error;
use crate::execution::{
    execution_job::ExecutionJob, execution_result::ExecutionResult, executor::Executor,
};
use crate::session::{
    session_controller::SessionController, session_repository::SessionRepository,
};

pub struct Sandbox<A, C, E> {
    analyzer: A,
    controller: C,
    executor: E,
}

pub fn sandbox<A, C, E>(analyzer: A, controller: C, executor: E) -> Sandbox<A, C, E> {
    Sandbox {
        analyzer,
        controller,
        executor,
    }
}

impl<A: Analyzer, C: SessionController, E: Executor> Sandbox<A, C, E> {
    pub async fn execute(
        &self,
        sessions: &mut impl SessionRepository,
        job: &ExecutionJob,
    ) -> Result<ExecutionResult, Error> {
        let mut session = sessions.load(&job.session_id).await?.unwrap_or_default();
        let analysis = self.analyzer.analyze(&job.code).await?;
        analysis.ensure_complete()?;
        let plan = self.controller.prepare(&session, &analysis)?;
        let result = self.executor.execute(job, &plan, &self.controller).await?;
        if result.exit_code != 0 {
            return Ok(result);
        }
        let changes = self.controller.validate_result(&session, &plan, &result)?;
        session.state = self.controller.apply_changes(&session, changes)?;
        sessions.save(&job.session_id, &session).await?;
        Ok(result)
    }
}
