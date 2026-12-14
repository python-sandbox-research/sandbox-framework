use crate::session::session_state::SessionState;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StateChanges {
    pub updates: SessionState,
    pub removed: Vec<String>,
}
