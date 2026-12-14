use crate::session::{access_policy::AccessPolicy, session_state::SessionState};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionContext {
    pub state: SessionState,
    pub permissions: AccessPolicy,
}
