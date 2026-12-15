use crate::support::pipeline_probe::PipelineProbe;
use sandbox_framework::Sandbox;
use sandbox_framework::session::{data_access::DataAccess, state_controller::StateController};

#[tokio::test]
async fn a_step_can_only_read_and_update_authorized_variables() {
    let mut probe = PipelineProbe::new(None);
    probe
        .analysis
        .inputs
        .push(DataAccess::Variable("secret".into()));
    probe
        .analysis
        .writes
        .push(DataAccess::Variable("secret".into()));
    let sandbox = Sandbox::new(&probe, StateController, &probe);
    assert!(sandbox.execute(&mut &probe, &probe.job).await.is_err());
    probe.result.projection.remove("secret");
    let sandbox = Sandbox::new(&probe, StateController, &probe);
    sandbox.execute(&mut &probe, &probe.job).await.unwrap();
}
