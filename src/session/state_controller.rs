use crate::analysis::analysis_result::AnalysisResult;
use crate::error::Error;
use crate::execution::{execution_plan::ExecutionPlan, execution_result::ExecutionResult};
use crate::files::{file_decision::FileDecision, file_request::FileRequest};
use crate::port_future::PortFuture;
use crate::session::session_controller::SessionController;
use crate::session::{
    access_policy::AccessPolicy, session_context::SessionContext, session_state::SessionState,
    state_changes::StateChanges,
};

/// Canned plans and changes for the mock pipeline; no code or guest-result analysis.
#[derive(Default)]
pub struct StateController {
    pub plan: ExecutionPlan,
    pub changes: StateChanges,
}

impl SessionController for StateController {
    fn prepare(
        &self,
        _: &SessionContext,
        analysis: &AnalysisResult,
    ) -> Result<ExecutionPlan, Error> {
        println!(
            "Mock preparation: inputs={} writes={} files={}",
            analysis.inputs.len(),
            analysis.writes.len(),
            analysis.files.len()
        );
        Ok(self.plan.clone())
    }

    fn authorize_file<'a>(
        &'a self,
        _: &'a AccessPolicy,
        _: &'a FileRequest,
    ) -> PortFuture<'a, Result<FileDecision, Error>> {
        // The mock never opens host files or grants access.
        Box::pin(async { Ok(FileDecision::Denied) })
    }

    fn validate_result(
        &self,
        _: &SessionContext,
        _: &ExecutionPlan,
        _: &ExecutionResult,
    ) -> Result<StateChanges, Error> {
        println!("Mock result validation");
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
