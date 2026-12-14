use crate::execution::execution_outcome::ExecutionOutcome;
use crate::session::session_state::SessionState;
use std::collections::BTreeMap;

/// Untrusted guest output; only the controller may turn it into StateChanges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionResult {
    pub outcome: ExecutionOutcome,
    pub projection: SessionState,
    pub retained_keys: BTreeMap<String, usize>,
}
