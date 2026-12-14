use crate::execution::execution_outcome::ExecutionOutcome;
use crate::session::session_state::SessionState;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProcessedExecution {
    pub outcome: ExecutionOutcome,
    pub state: SessionState,
}
