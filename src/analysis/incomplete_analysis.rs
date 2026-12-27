use super::analysis_result::AnalysisResult;
use std::fmt;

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
