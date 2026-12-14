use crate::session::{access_policy::AccessPolicy, session_state::SessionState};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExecutionPlan {
    pub policy: AccessPolicy,
    pub projection: SessionState,
}
