use crate::error::Error;
use crate::execution::execution_job::ExecutionJob;
use crate::execution::{execution_plan::ExecutionPlan, execution_result::ExecutionResult};
use crate::session::session_controller::SessionController;

pub trait Executor: Send + Sync {
    fn execute(
        &self,
        job: &ExecutionJob,
        plan: &ExecutionPlan,
        controller: &impl SessionController,
    ) -> impl Future<Output = Result<ExecutionResult, Error>> + Send;
}
