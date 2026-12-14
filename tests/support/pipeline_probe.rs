use crate::support::phase::Phase;
use sandbox_framework::analysis::{analysis_result::AnalysisResult, analyzer::Analyzer};
use sandbox_framework::execution::{
    execution_job::ExecutionJob, execution_outcome::ExecutionOutcome,
    execution_plan::ExecutionPlan, execution_result::ExecutionResult, executor::Executor,
    process_execution::ProcessExecution,
};
use sandbox_framework::files::{
    file_decision::FileDecision, file_mode::FileMode, file_request::FileRequest,
};
use sandbox_framework::session::{
    access_policy::AccessPolicy, data_access::DataAccess, session_context::SessionContext,
    session_controller::SessionController, session_state::SessionState,
    state_changes::StateChanges,
};
use sandbox_framework::{error::Error, port_future::PortFuture};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct PipelineProbe {
    pub events: Arc<Mutex<Vec<Phase>>>,
    pub job: ExecutionJob,
    pub session: SessionContext,
    pub analysis: AnalysisResult,
    pub plan: ExecutionPlan,
    pub result: ExecutionResult,
    pub changes: StateChanges,
    pub failure: Option<Phase>,
}

impl PipelineProbe {
    pub fn new(failure: Option<Phase>) -> Self {
        let session = SessionContext {
            state: [
                ("price".into(), b"10".to_vec()),
                ("secret".into(), b"hidden".to_vec()),
            ]
            .into(),
            permissions: AccessPolicy {
                read: vec![DataAccess::Variable("price".into())],
                write: vec![DataAccess::Variable("price".into())],
                files: vec![],
            },
        };
        Self {
            events: Default::default(),
            job: ExecutionJob {
                id: uuid::uuid!("b72c7f18-5c53-8d18-938a-e66fa7463cc0"),
                session_id: "session".into(),
                step_number: 1,
                code: "opaque source kept unchanged".into(),
                language: "python".into(),
                version: "3.15".into(),
            },
            analysis: AnalysisResult {
                inputs: vec![DataAccess::Variable("price".into())],
                writes: vec![DataAccess::Variable("price".into())],
                files: vec![FileRequest {
                    path: "/reports/computed.csv".into(),
                    mode: FileMode::Read,
                }],
            },
            plan: ExecutionPlan {
                policy: session.permissions.clone(),
                projection: [("price".into(), b"10".to_vec())].into(),
            },
            result: ExecutionResult {
                outcome: ExecutionOutcome::Mocked,
                projection: [
                    ("price".into(), b"11".to_vec()),
                    ("secret".into(), b"untrusted overwrite".to_vec()),
                ]
                .into(),
                retained_keys: Default::default(),
            },
            changes: StateChanges {
                updates: [("price".into(), b"11".to_vec())].into(),
                removed: vec![],
            },
            session,
            failure,
        }
    }

    pub fn process(&self) -> ProcessExecution {
        ProcessExecution::new(
            Box::new(self.clone()),
            Box::new(self.clone()),
            Box::new(self.clone()),
        )
    }

    fn enter(&self, phase: Phase) -> Result<(), Error> {
        self.events.lock().unwrap().push(phase);
        if self.failure == Some(phase) {
            let kind = if phase == Phase::Execute {
                std::io::ErrorKind::TimedOut
            } else {
                std::io::ErrorKind::Other
            };
            return Err(std::io::Error::new(kind, format!("failed at {phase:?}")).into());
        }
        Ok(())
    }
}

impl Analyzer for PipelineProbe {
    fn analyze<'a>(
        &'a self,
        job: &'a ExecutionJob,
    ) -> PortFuture<'a, Result<AnalysisResult, Error>> {
        Box::pin(async move {
            self.enter(Phase::Analyze)?;
            assert_eq!(job, &self.job);
            Ok(self.analysis.clone())
        })
    }
}

impl SessionController for PipelineProbe {
    fn prepare(
        &self,
        session: &SessionContext,
        analysis: &AnalysisResult,
    ) -> Result<ExecutionPlan, Error> {
        self.enter(Phase::Prepare)?;
        assert_eq!(session, &self.session);
        assert_eq!(analysis, &self.analysis);
        Ok(self.plan.clone())
    }

    fn authorize_file<'a>(
        &'a self,
        policy: &'a AccessPolicy,
        request: &'a FileRequest,
    ) -> PortFuture<'a, Result<FileDecision, Error>> {
        Box::pin(async move {
            self.enter(Phase::FileAccess)?;
            assert_eq!(policy, &self.plan.policy);
            assert_eq!(request, &self.analysis.files[0]);
            Ok(FileDecision::Denied)
        })
    }

    fn validate_result(
        &self,
        session: &SessionContext,
        plan: &ExecutionPlan,
        result: &ExecutionResult,
    ) -> Result<StateChanges, Error> {
        self.enter(Phase::Validate)?;
        assert_eq!(session, &self.session);
        assert_eq!(plan, &self.plan);
        assert_eq!(result, &self.result);
        Ok(self.changes.clone())
    }

    fn apply_changes(
        &self,
        session: &SessionContext,
        changes: StateChanges,
    ) -> Result<SessionState, Error> {
        self.enter(Phase::Apply)?;
        assert_eq!(session, &self.session);
        assert_eq!(changes, self.changes);
        let mut state = session.state.clone();
        state.extend(changes.updates);
        Ok(state)
    }
}

impl Executor for PipelineProbe {
    fn execute<'a>(
        &'a self,
        job: &'a ExecutionJob,
        plan: &'a ExecutionPlan,
        controller: &'a dyn SessionController,
    ) -> PortFuture<'a, Result<ExecutionResult, Error>> {
        Box::pin(async move {
            self.enter(Phase::Execute)?;
            assert_eq!(job, &self.job);
            assert_eq!(plan, &self.plan);
            assert!(!plan.projection.contains_key("secret"));
            // A guest may handle a denied file operation and still finish the step.
            let access = controller
                .authorize_file(&plan.policy, &self.analysis.files[0])
                .await?;
            assert_eq!(access, FileDecision::Denied);
            Ok(self.result.clone())
        })
    }
}
