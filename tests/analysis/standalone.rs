use sandbox_framework::analysis::analysis_result::AnalysisResult;
use sandbox_framework::analysis::analyzer::Analyzer;
use sandbox_framework::analysis::code_analyzer::CodeAnalyzer;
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
        files: vec![],
    };
    let analyzer = CodeAnalyzer {
        analysis: expected.clone(),
    };

    assert_eq!(analyzer.analyze(&code).await.unwrap(), expected);
}
