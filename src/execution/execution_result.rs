use crate::session::session_state::SessionState;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExecutionResult {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
    pub projection: SessionState,
    pub retained_keys: BTreeMap<String, usize>,
}
