use sandbox_framework::analysis::analysis_gap::{AnalysisGap, GapKind};
use sandbox_framework::analysis::analysis_result::AnalysisResult;
use sandbox_framework::analysis::analyzer::Analyzer;
use sandbox_framework::analysis::code_analyzer::CodeAnalyzer;
use sandbox_framework::analysis::diagnostic::Diagnostic;
use sandbox_framework::analysis::requirement::{Requirement, ValueType};
use sandbox_framework::code::source_code::SourceCode;
use sandbox_framework::session::data_access::DataAccess;

#[tokio::test]
async fn analyzer_accepts_source_without_a_job_or_session() {
    let code = SourceCode {
        text: "total = price * 2".into(),
        language: "python".into(),
        version: "3.13".into(),
    };
    let expected = AnalysisResult {
        inputs: vec![DataAccess::Variable("price".into())],
        writes: vec![DataAccess::Variable("total".into())],
        ..Default::default()
    };
    let analyzer = CodeAnalyzer {
        analysis: expected.clone(),
    };

    assert_eq!(analyzer.analyze(&code).await.unwrap(), expected);
}

#[tokio::test]
async fn code_analyzer_preserves_known_effects_and_the_reason_analysis_stopped() {
    let code = SourceCode {
        text: "price = order[\"price\"]\nprocess(price)".into(),
        language: "python".into(),
        version: "3.13".into(),
    };
    let analyzer = CodeAnalyzer {
        analysis: AnalysisResult {
            runtime_id: Some("cpython-test-build".into()),
            inputs: vec![
                DataAccess::DictionaryKey {
                    variable: "order".into(),
                    key: "price".into(),
                },
                DataAccess::Variable("process".into()),
            ],
            writes: vec![DataAccess::Variable("price".into())],
            requirements: vec![Requirement::ValueType {
                target: DataAccess::Variable("order".into()),
                expected: ValueType::Dictionary,
            }],
            gaps: vec![AnalysisGap {
                kind: GapKind::UnresolvedCall,
                diagnostic: Diagnostic {
                    message: "Unknown call target".into(),
                    span: Some(23..37),
                    ..Default::default()
                },
            }],
            ..Default::default()
        },
    };

    let report = analyzer.analyze(&code).await.unwrap();
    assert!(!report.is_complete());
    let span = report.gaps[0].diagnostic.span.clone().unwrap();
    assert_eq!(&code.text[span], "process(price)");
    assert_eq!(report, analyzer.analysis);
}
