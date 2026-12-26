use crate::analysis::analysis_result::AnalysisResult;
use crate::error::Error;
use crate::execution::{execution_plan::ExecutionPlan, execution_result::ExecutionResult};
use crate::files::{file_decision::FileDecision, file_request::FileRequest};
use crate::session::{
    access_policy::AccessPolicy, session_context::SessionContext, session_state::SessionState,
    state_changes::StateChanges,
};

pub trait SessionController: Send + Sync {
    /// Verify the report's runtime and requirements against trusted state.
    /// Reject unverifiable assumptions before authorizing any execution.
    fn prepare(
        &self,
        session: &SessionContext,
        analysis: &AnalysisResult,
    ) -> Result<ExecutionPlan, Error>;
    fn authorize_file(
        &self,
        policy: &AccessPolicy,
        request: &FileRequest,
    ) -> impl Future<Output = Result<FileDecision, Error>> + Send;
    fn validate_result(
        &self,
        session: &SessionContext,
        plan: &ExecutionPlan,
        result: &ExecutionResult,
    ) -> Result<StateChanges, Error>;
    fn apply_changes(
        &self,
        session: &SessionContext,
        changes: StateChanges,
    ) -> Result<SessionState, Error>;
}
