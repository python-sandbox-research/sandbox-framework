use crate::error::Error;
use crate::execution::execution_job::ExecutionJob;
use crate::execution::{execution_plan::ExecutionPlan, execution_result::ExecutionResult};
use crate::port_future::PortFuture;
use crate::session::session_controller::SessionController;

pub trait Executor: Send + Sync {
    fn execute<'a>(
        &'a self,
        job: &'a ExecutionJob,
        plan: &'a ExecutionPlan,
        controller: &'a dyn SessionController,
    ) -> PortFuture<'a, Result<ExecutionResult, Error>>;
}
