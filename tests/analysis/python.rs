use crate::support::{phase::Phase, pipeline_probe::pipeline_probe};
use sandbox_framework::analysis::analysis_gap::GapKind;
use sandbox_framework::analysis::analysis_result::{AnalysisResult, IncompleteAnalysis};
use sandbox_framework::analysis::analyzer::Analyzer;
use sandbox_framework::analysis::python::{PythonAnalyzer, PythonParseError};
use sandbox_framework::code::source_code::SourceCode;

fn source(text: &str, version: &str) -> SourceCode {
    SourceCode {
        text: text.into(),
        language: "python".into(),
        version: version.into(),
    }
}

#[tokio::test]
async fn empty_and_pass_only_modules_have_no_effects() {
    for version in ["3.11", "3.12", "3.13", "3.14", "3.15"] {
        for text in ["", "# комментарий\n", "pass; pass\n"] {
            let report = PythonAnalyzer
                .analyze(&source(text, version))
                .await
                .unwrap();
            assert_eq!(report, AnalysisResult::default());
        }
    }
}

#[tokio::test]
async fn unknown_language_or_version_cannot_use_a_fallback_grammar() {
    let mut code = source("pass", "3.13");
    code.language = "javascript".into();
    let err = PythonAnalyzer.analyze(&code).await.unwrap_err();
    assert_eq!(
        err.downcast_ref::<PythonParseError>(),
        Some(&PythonParseError::UnsupportedLanguage(code.language))
    );
    for version in ["", "3", "3.13.1", "3.16"] {
        let err = PythonAnalyzer
            .analyze(&source("pass", version))
            .await
            .unwrap_err();
        assert_eq!(
            err.downcast_ref::<PythonParseError>(),
            Some(&PythonParseError::UnsupportedVersion(version.into()))
        );
    }
}

#[tokio::test]
async fn version_specific_syntax_is_checked_before_analysis() {
    for (text, older, supported) in [
        ("type Price = int", "3.11", "3.12"),
        ("message = t'price {price}'", "3.13", "3.14"),
    ] {
        let err = PythonAnalyzer
            .analyze(&source(text, older))
            .await
            .unwrap_err();
        let PythonParseError::Syntax(diagnostics) = err.downcast_ref().unwrap() else {
            panic!("expected a syntax error for Python {older}");
        };
        assert!(diagnostics[0].span.is_some());
        assert!(diagnostics[0].message.contains(older));

        let report = PythonAnalyzer
            .analyze(&source(text, supported))
            .await
            .unwrap();
        assert!(!report.is_complete());
    }
}

#[tokio::test]
async fn syntax_errors_across_the_module_take_precedence_over_analysis_gaps() {
    let code = source("type Price = int\nцена = )\n", "3.11");
    let err = PythonAnalyzer.analyze(&code).await.unwrap_err();
    let PythonParseError::Syntax(errors) = err.downcast_ref().unwrap() else {
        panic!("expected syntax diagnostics");
    };
    assert!(errors.len() >= 2);
    assert!(errors[0].message.contains("3.11"));
    let offset = code.text.find(')').unwrap();
    assert!(errors.iter().any(|e| e.span == Some(offset..offset + 1)));
}

#[tokio::test]
async fn a_valid_statement_without_an_effect_model_keeps_its_byte_range() {
    let code = source("# пример\npass\nцена = order[\"price\"]\n", "3.13");
    let report = PythonAnalyzer.analyze(&code).await.unwrap();
    assert!(!report.is_complete());
    let gap = &report.gaps[0];
    assert_eq!(gap.kind, GapKind::UnsupportedSyntax);
    let span = gap.diagnostic.span.clone().unwrap();
    assert_eq!(&code.text[span], "цена = order[\"price\"]");
}

#[tokio::test]
async fn malformed_and_unanalyzed_programs_never_reach_the_controller() {
    for text in ["if :", "total = price * 2"] {
        let mut probe = pipeline_probe(None);
        probe.job.code = source(text, "3.13");
        let sandbox = sandbox_framework::sandbox(PythonAnalyzer, &probe, &probe);
        let err = sandbox.execute(&mut &probe, &probe.job).await.unwrap_err();
        if text == "if :" {
            assert!(err.is::<PythonParseError>());
        } else {
            assert!(err.is::<IncompleteAnalysis>());
        }
        assert_eq!(*probe.events.lock().unwrap(), [Phase::Load]);
    }
}
