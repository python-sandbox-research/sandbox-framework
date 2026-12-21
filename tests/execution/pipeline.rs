use crate::support::{phase::Phase, pipeline_probe::pipeline_probe};

#[tokio::test]
async fn a_denied_file_request_does_not_prevent_a_valid_session_update() {
    let probe = pipeline_probe(None);
    let sandbox = sandbox_framework::sandbox(&probe, &probe, &probe);
    let result = sandbox.execute(&mut &probe, &probe.job).await.unwrap();
    assert_eq!(result, probe.result);
    assert_eq!(
        *probe.events.lock().unwrap(),
        [
            Phase::Load,
            Phase::Analyze,
            Phase::Prepare,
            Phase::Execute,
            Phase::FileAccess,
            Phase::Validate,
            Phase::Apply,
            Phase::Save,
        ]
    );
}
