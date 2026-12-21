use crate::support::{phase::Phase, pipeline_probe::pipeline_probe};

#[tokio::test]
async fn failures_stop_the_pipeline_and_propagate_to_the_caller() {
    let stages = [
        Phase::Load,
        Phase::Analyze,
        Phase::Prepare,
        Phase::Execute,
        Phase::FileAccess,
        Phase::Validate,
        Phase::Apply,
        Phase::Save,
    ];
    for (index, phase) in stages.iter().enumerate() {
        let probe = pipeline_probe(Some(*phase));
        let sandbox = sandbox_framework::sandbox(&probe, &probe, &probe);
        assert!(sandbox.execute(&mut &probe, &probe.job).await.is_err());
        assert_eq!(*probe.events.lock().unwrap(), stages[..=index]);
    }
}
