pub use super::incomplete_analysis::IncompleteAnalysis;
use super::{analysis_gap::AnalysisGap, diagnostic::Diagnostic, requirement::Requirement};
use crate::files::file_request::FileRequest;
use crate::session::data_access::DataAccess;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AnalysisResult {
    pub runtime_id: Option<String>,
    pub requirements: Vec<Requirement>,
    pub inputs: Vec<DataAccess>,
    pub writes: Vec<DataAccess>,
    pub files: Vec<FileRequest>,
    pub gaps: Vec<AnalysisGap>,
    pub diagnostics: Vec<Diagnostic>,
}

impl AnalysisResult {
    pub fn is_complete(&self) -> bool {
        self.gaps.is_empty()
    }

    pub fn ensure_complete(&self) -> Result<(), IncompleteAnalysis> {
        if self.is_complete() {
            return Ok(());
        }
        Err(IncompleteAnalysis {
            report: Box::new(self.clone()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{AnalysisGap, AnalysisResult, DataAccess, Diagnostic, FileRequest, Requirement};
    use crate::analysis::analysis_gap::GapKind;
    use crate::files::file_mode::FileMode;

    #[test]
    fn empty_report_is_complete() {
        let report = AnalysisResult::default();

        assert!(report.is_complete());
        report.ensure_complete().unwrap();
    }

    #[test]
    fn requirements_and_diagnostics_do_not_make_analysis_incomplete() {
        let report = AnalysisResult {
            requirements: vec![Requirement::Binding("price".into())],
            diagnostics: vec![Diagnostic {
                message: "Unused variable".into(),
                ..Default::default()
            }],
            ..Default::default()
        };

        assert!(report.is_complete());
        report.ensure_complete().unwrap();
    }

    #[test]
    fn a_single_gap_makes_analysis_incomplete() {
        let report = AnalysisResult {
            gaps: vec![AnalysisGap {
                kind: GapKind::DynamicKey,
                diagnostic: Diagnostic::default(),
            }],
            ..Default::default()
        };

        assert!(!report.is_complete());
        assert!(report.ensure_complete().is_err());
    }

    #[test]
    fn incomplete_analysis_preserves_the_entire_report() {
        let report = AnalysisResult {
            runtime_id: Some("cpython-test-build".into()),
            requirements: vec![Requirement::Binding("price".into())],
            inputs: vec![DataAccess::Variable("price".into())],
            writes: vec![DataAccess::Variable("total".into())],
            files: vec![FileRequest {
                path: "prices.csv".into(),
                mode: FileMode::Read,
            }],
            gaps: vec![
                AnalysisGap {
                    kind: GapKind::UnresolvedCall,
                    diagnostic: Diagnostic {
                        message: "Unknown call target".into(),
                        span: Some(0..10),
                        ..Default::default()
                    },
                },
                AnalysisGap {
                    kind: GapKind::BudgetExceeded,
                    diagnostic: Diagnostic::default(),
                },
            ],
            diagnostics: vec![Diagnostic {
                message: "Unused variable".into(),
                ..Default::default()
            }],
        };

        let error = report.ensure_complete().unwrap_err();
        assert_eq!(error.report.as_ref(), &report);
    }
}
