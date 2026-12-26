use super::{analysis_gap::AnalysisGap, diagnostic::Diagnostic, requirement::Requirement};
use crate::files::file_request::FileRequest;
use crate::session::data_access::DataAccess;
use std::fmt;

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

#[derive(Debug)]
pub struct IncompleteAnalysis {
    pub report: Box<AnalysisResult>,
}

impl fmt::Display for IncompleteAnalysis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Incomplete analysis")?;
        if let Some(gap) = self.report.gaps.first() {
            write!(f, " ({:?}): {}", gap.kind, gap.diagnostic.message)?;
        }
        Ok(())
    }
}

impl std::error::Error for IncompleteAnalysis {}
