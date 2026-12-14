use crate::session::session_state::SessionState;

/// Controller-approved changes to full host values, after projection validation and merging.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StateChanges {
    pub updates: SessionState,
    pub removed: Vec<String>,
}
