use crate::analysis::analysis_result::AnalysisResult;
use crate::analysis::requirement::Requirement;
use crate::error::Error;
use crate::execution::{execution_plan::ExecutionPlan, execution_result::ExecutionResult};
use crate::files::{file_decision::FileDecision, file_request::FileRequest};
use crate::session::{
    access_policy::AccessPolicy, data_access::DataAccess, session_context::SessionContext,
    session_controller::SessionController, session_state::SessionState,
    state_changes::StateChanges,
};

#[derive(Default)]
pub struct StateController;

fn verify_requirements(session: &SessionContext, analysis: &AnalysisResult) -> Result<(), Error> {
    if analysis.runtime_id.is_some() {
        return Err("StateController cannot verify the runtime build".into());
    }
    for requirement in &analysis.requirements {
        match requirement {
            Requirement::Binding(name) => {
                let access = DataAccess::Variable(name.clone());
                if !session.permissions.read.contains(&access) || !session.state.contains_key(name)
                {
                    return Err(format!("Required binding {name:?} is unavailable").into());
                }
            }
            // Session values are opaque bytes until the typed codec is available.
            Requirement::ValueType { target, expected } => {
                return Err(format!("Cannot verify type {expected:?} for {target:?}").into());
            }
            Requirement::Exportable(name) => {
                return Err(format!("Cannot verify export of {name:?}").into());
            }
        }
    }
    Ok(())
}

impl SessionController for StateController {
    fn prepare(
        &self,
        session: &SessionContext,
        analysis: &AnalysisResult,
    ) -> Result<ExecutionPlan, Error> {
        analysis.ensure_complete()?;
        verify_requirements(session, analysis)?;
        if analysis
            .inputs
            .iter()
            .chain(&analysis.writes)
            .any(|access| matches!(access, DataAccess::DictionaryKey { .. }))
        {
            return Err("StateController does not support dictionary key projections".into());
        }
        let mut plan = ExecutionPlan::default();
        for input in &analysis.inputs {
            if let DataAccess::Variable(name) = input
                && session.permissions.read.contains(input)
                && let Some(value) = session.state.get(name)
            {
                plan.policy.read.push(input.clone());
                plan.projection.insert(name.clone(), value.clone());
            }
        }
        plan.policy.write = analysis
            .writes
            .iter()
            .filter(|access| session.permissions.write.contains(access))
            .cloned()
            .collect();
        plan.policy.files = analysis
            .files
            .iter()
            .filter(|file| session.permissions.files.contains(file))
            .cloned()
            .collect();
        Ok(plan)
    }

    async fn authorize_file(
        &self,
        policy: &AccessPolicy,
        request: &FileRequest,
    ) -> Result<FileDecision, Error> {
        Ok(if policy.files.contains(request) {
            FileDecision::Allowed
        } else {
            FileDecision::Denied
        })
    }

    fn validate_result(
        &self,
        session: &SessionContext,
        plan: &ExecutionPlan,
        result: &ExecutionResult,
    ) -> Result<StateChanges, Error> {
        let mut changes = StateChanges::default();
        for (name, value) in &result.projection {
            if plan.projection.get(name) == Some(value) {
                continue;
            }
            let variable = DataAccess::Variable(name.clone());
            if !plan.policy.write.contains(&variable)
                || !session.permissions.write.contains(&variable)
            {
                return Err("Result contains an unauthorized write".into());
            }
            changes.updates.insert(name.clone(), value.clone());
        }
        Ok(changes)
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
