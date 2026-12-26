use crate::support::{phase::Phase, pipeline_probe::pipeline_probe};
use sandbox_framework::analysis::analysis_gap::{AnalysisGap, GapKind};
use sandbox_framework::analysis::analysis_result::{AnalysisResult, IncompleteAnalysis};
use sandbox_framework::analysis::diagnostic::Diagnostic;
use sandbox_framework::analysis::requirement::{Requirement, ValueType};
use sandbox_framework::session::data_access::DataAccess;
use sandbox_framework::session::session_controller::SessionController;
use sandbox_framework::session::state_controller::StateController;

#[tokio::test]
async fn a_gap_stops_the_pipeline_before_even_a_custom_controller_can_plan() {
    let mut probe = pipeline_probe(None);
    probe.analysis.gaps.push(AnalysisGap {
        kind: GapKind::BudgetExceeded,
        diagnostic: Diagnostic {
            message: "Call depth exceeded".into(),
            module: Some("orders".into()),
            call_chain: vec!["cost".into(), "lookup".into()],
            ..Default::default()
        },
    });

    let sandbox = sandbox_framework::sandbox(&probe, &probe, &probe);
    let err = sandbox.execute(&mut &probe, &probe.job).await.unwrap_err();
    assert_eq!(*probe.events.lock().unwrap(), [Phase::Load, Phase::Analyze]);
    let failure = err.downcast_ref::<IncompleteAnalysis>().unwrap();
    assert_eq!(*failure.report, probe.analysis);
    assert!(failure.to_string().contains("Call depth exceeded"));

    let err = StateController
        .prepare(&probe.session, &probe.analysis)
        .unwrap_err();
    assert!(err.is::<IncompleteAnalysis>());
}

#[test]
fn diagnostics_and_binding_checks_do_not_add_inputs() {
    let probe = pipeline_probe(None);
    let report = AnalysisResult {
        requirements: vec![Requirement::Binding("price".into())],
        diagnostics: vec![Diagnostic {
            message: "The old price is overwritten".into(),
            ..Default::default()
        }],
        ..Default::default()
    };
    assert!(report.is_complete());
    let plan = StateController.prepare(&probe.session, &report).unwrap();
    assert!(plan.projection.is_empty());
    assert!(plan.policy.read.is_empty());
}

#[test]
fn a_complete_report_can_still_have_unverified_requirements() {
    let mut probe = pipeline_probe(None);
    probe
        .session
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
        assert!(StateController.prepare(&probe.session, &report).is_err());
    }

    let report = AnalysisResult {
        runtime_id: Some("unverified-build".into()),
        ..Default::default()
    };
    assert!(StateController.prepare(&probe.session, &report).is_err());
}

#[test]
fn unsupported_key_access_cannot_silently_disappear_from_a_plan() {
    let probe = pipeline_probe(None);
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
        assert!(StateController.prepare(&probe.session, &report).is_err());
    }
}
