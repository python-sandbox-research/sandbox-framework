use crate::support::{phase::Phase, pipeline_probe::PipelineProbe};
use sandbox_framework::Sandbox;

#[tokio::test]
async fn program_failure_and_timeout_return_output_without_saving_changes() {
    for exit_code in [7, 124, 125] {
        let mut probe = PipelineProbe::new(None);
        probe.result.exit_code = exit_code;
        probe.result.stderr = "failed".into();
        let sandbox = Sandbox::new(&probe, &probe, &probe);
        let result = sandbox.execute(&mut &probe, &probe.job).await.unwrap();
        assert_eq!(result.exit_code, exit_code);
        assert_eq!(result.stderr, "failed");
        assert_eq!(
            *probe.events.lock().unwrap(),
            [
                Phase::Load,
                Phase::Analyze,
                Phase::Prepare,
                Phase::Execute,
                Phase::FileAccess
            ]
        );
    }
}
