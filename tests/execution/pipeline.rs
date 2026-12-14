use crate::support::{phase::Phase, pipeline_probe::PipelineProbe};
use sandbox_framework::execution::execution_outcome::ExecutionOutcome;

#[tokio::test]
async fn stages_exchange_data_and_a_denied_file_request_does_not_reject_the_step() {
    let probe = PipelineProbe::new(None);
    let original = probe.session.clone();
    let result = probe
        .process()
        .execute(&probe.job, &probe.session)
        .await
        .unwrap();
    assert_eq!(result.outcome, ExecutionOutcome::Mocked);
    assert_eq!(result.state["price"], b"11");
    assert_eq!(result.state["secret"], b"hidden");
    assert_eq!(probe.session, original, "the caller owns persistence");
    assert_eq!(
        *probe.events.lock().unwrap(),
        [
            Phase::Analyze,
            Phase::Prepare,
            Phase::Execute,
            Phase::FileAccess,
            Phase::Validate,
            Phase::Apply
        ]
    );
}
