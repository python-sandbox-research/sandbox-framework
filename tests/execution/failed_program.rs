use crate::support::{phase::Phase, pipeline_probe::pipeline_probe};

#[tokio::test]
async fn program_failure_and_timeout_return_output_without_saving_changes() {
    for exit_code in [7, 124, 125] {
        let mut probe = pipeline_probe(None);
        probe.result.exit_code = exit_code;
        probe.result.stderr = "failed".into();
        let sandbox = sandbox_framework::sandbox(&probe, &probe, &probe);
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
