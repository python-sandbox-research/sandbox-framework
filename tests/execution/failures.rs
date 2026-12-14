use crate::support::{phase::Phase, pipeline_probe::PipelineProbe};

#[tokio::test]
async fn failures_and_timeout_produce_no_state_update_and_stop_dependent_stages() {
    let stages = [
        Phase::Analyze,
        Phase::Prepare,
        Phase::Execute,
        Phase::FileAccess,
        Phase::Validate,
        Phase::Apply,
    ];
    for (index, phase) in stages.iter().enumerate() {
        let probe = PipelineProbe::new(Some(*phase));
        let original = probe.session.clone();
        assert!(
            probe
                .process()
                .execute(&probe.job, &probe.session)
                .await
                .is_err()
        );
        assert_eq!(probe.session, original);
        assert_eq!(*probe.events.lock().unwrap(), stages[..=index]);
    }
}
