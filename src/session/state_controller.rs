use super::verify_requirements::verify_requirements;
use crate::analysis::analysis_result::AnalysisResult;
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

#[cfg(test)]
mod tests {
    use super::StateController;
    use crate::analysis::analysis_gap::{AnalysisGap, GapKind};
    use crate::analysis::analysis_result::{AnalysisResult, IncompleteAnalysis};
    use crate::analysis::diagnostic::Diagnostic;
    use crate::analysis::requirement::{Requirement, ValueType};
    use crate::execution::execution_result::ExecutionResult;
    use crate::files::{
        file_decision::FileDecision, file_mode::FileMode, file_request::FileRequest,
    };
    use crate::session::access_policy::AccessPolicy;
    use crate::session::data_access::DataAccess;
    use crate::session::session_context::SessionContext;
    use crate::session::session_controller::SessionController;

    fn session() -> SessionContext {
        SessionContext {
            state: [
                ("price".into(), b"10".to_vec()),
                ("secret".into(), b"hidden".to_vec()),
            ]
            .into(),
            permissions: AccessPolicy {
                read: vec![DataAccess::Variable("price".into())],
                write: vec![DataAccess::Variable("price".into())],
                ..Default::default()
            },
        }
    }

    #[test]
    fn prepare_rejects_incomplete_analysis() {
        let report = AnalysisResult {
            gaps: vec![AnalysisGap {
                kind: GapKind::BudgetExceeded,
                diagnostic: Diagnostic::default(),
            }],
            ..Default::default()
        };
        let error = StateController.prepare(&session(), &report).unwrap_err();
        assert!(error.is::<IncompleteAnalysis>());
    }

    #[test]
    fn diagnostics_and_binding_checks_do_not_add_inputs() {
        let session = session();
        let report = AnalysisResult {
            requirements: vec![Requirement::Binding("price".into())],
            diagnostics: vec![Diagnostic {
                message: "The old price is overwritten".into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        assert!(report.is_complete());
        let plan = StateController.prepare(&session, &report).unwrap();
        assert!(plan.projection.is_empty());
        assert!(plan.policy.read.is_empty());
    }

    #[test]
    fn a_complete_report_can_still_have_unverified_requirements() {
        let mut session = session();
        session
            .permissions
            .read
            .push(DataAccess::Variable("missing".into()));
        for requirement in [
            Requirement::Binding("missing".into()),
            Requirement::Binding("secret".into()),
            Requirement::ValueType {
                target: DataAccess::Variable("price".into()),
                expected: ValueType::Integer,
            },
            Requirement::Exportable("price".into()),
        ] {
            let report = AnalysisResult {
                requirements: vec![requirement],
                ..Default::default()
            };
            assert!(report.is_complete());
            assert!(StateController.prepare(&session, &report).is_err());
        }

        let report = AnalysisResult {
            runtime_id: Some("unverified-build".into()),
            ..Default::default()
        };
        assert!(StateController.prepare(&session, &report).is_err());
    }

    #[test]
    fn unsupported_key_access_cannot_silently_disappear_from_a_plan() {
        let session = session();
        let key = DataAccess::DictionaryKey {
            variable: "order".into(),
            key: "price".into(),
        };
        for report in [
            AnalysisResult {
                inputs: vec![key.clone()],
                ..Default::default()
            },
            AnalysisResult {
                writes: vec![key],
                ..Default::default()
            },
        ] {
            assert!(StateController.prepare(&session, &report).is_err());
        }
    }

    #[test]
    fn a_step_can_only_read_and_update_authorized_variables() {
        let session = session();
        let requested = vec![
            DataAccess::Variable("price".into()),
            DataAccess::Variable("secret".into()),
        ];
        let report = AnalysisResult {
            inputs: requested.clone(),
            writes: requested,
            ..Default::default()
        };
        let plan = StateController.prepare(&session, &report).unwrap();
        assert_eq!(plan.policy, session.permissions);
        assert_eq!(plan.projection.len(), 1);
        assert_eq!(plan.projection["price"], b"10");

        let mut result = ExecutionResult {
            projection: [
                ("price".into(), b"11".to_vec()),
                ("secret".into(), b"untrusted overwrite".to_vec()),
            ]
            .into(),
            ..Default::default()
        };
        assert!(
            StateController
                .validate_result(&session, &plan, &result)
                .is_err()
        );
        result.projection.remove("secret");
        let changes = StateController
            .validate_result(&session, &plan, &result)
            .unwrap();
        let state = StateController.apply_changes(&session, changes).unwrap();
        assert_eq!(state["price"], b"11");
        assert_eq!(state["secret"], b"hidden");
    }

    #[tokio::test]
    async fn file_access_requires_the_requested_mode_to_be_permitted() {
        let mut session = SessionContext::default();
        let read = FileRequest {
            path: "prices.csv".into(),
            mode: FileMode::Read,
        };
        let write = FileRequest {
            path: read.path.clone(),
            mode: FileMode::Write,
        };
        session.permissions.files.push(read.clone());
        let report = AnalysisResult {
            files: vec![read.clone(), write.clone()],
            ..Default::default()
        };
        let policy = StateController.prepare(&session, &report).unwrap().policy;
        assert_eq!(policy.files, session.permissions.files);
        for (request, expected) in [(read, FileDecision::Allowed), (write, FileDecision::Denied)] {
            let decision = StateController
                .authorize_file(&policy, &request)
                .await
                .unwrap();
            assert_eq!(decision, expected);
        }
    }
}
