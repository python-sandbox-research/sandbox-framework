use crate::analysis::analysis_result::AnalysisResult;
use crate::error::Error;
use crate::execution::{execution_plan::ExecutionPlan, execution_result::ExecutionResult};
use crate::files::{file_decision::FileDecision, file_request::FileRequest};
use crate::session::session_controller::SessionController;
use crate::session::{
    access_policy::AccessPolicy, session_context::SessionContext, session_state::SessionState,
    state_changes::StateChanges,
};

/// Returns configured plans and changes without inspecting guest output.
#[derive(Default)]
pub struct StateController {
    pub plan: ExecutionPlan,
    pub changes: StateChanges,
}

impl SessionController for StateController {
    fn prepare(&self, _: &SessionContext, _: &AnalysisResult) -> Result<ExecutionPlan, Error> {
        Ok(self.plan.clone())
    }

    async fn authorize_file(
        &self,
        _: &AccessPolicy,
        _: &FileRequest,
    ) -> Result<FileDecision, Error> {
        Ok(FileDecision::Denied)
    }

    fn validate_result(
        &self,
        _: &SessionContext,
        _: &ExecutionPlan,
        _: &ExecutionResult,
    ) -> Result<StateChanges, Error> {
        Ok(self.changes.clone())
    }

    fn apply_changes(
        &self,
        session: &SessionContext,
        changes: StateChanges,
    ) -> Result<SessionState, Error> {
        let mut state = session.state.clone();
        for key in changes.removed {
            state.remove(&key);
        }
        state.extend(changes.updates);
        Ok(state)
    }
}
