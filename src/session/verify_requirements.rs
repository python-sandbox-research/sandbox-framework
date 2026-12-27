use crate::analysis::analysis_result::AnalysisResult;
use crate::analysis::requirement::Requirement;
use crate::error::Error;
use crate::session::{data_access::DataAccess, session_context::SessionContext};

pub fn verify_requirements(
    session: &SessionContext,
    analysis: &AnalysisResult,
) -> Result<(), Error> {
    if analysis.runtime_id.is_some() {
        return Err("StateController cannot verify the runtime build".into());
    }
    for requirement in &analysis.requirements {
        match requirement {
            Requirement::Binding(name) => {
                let access = DataAccess::Variable(name.clone());
                if !session.permissions.read.contains(&access) || !session.state.contains_key(name)
                {
                    return Err(format!("Required binding {name:?} is unavailable").into());
                }
            }
            Requirement::ValueType { target, expected } => {
                return Err(format!("Cannot verify type {expected:?} for {target:?}").into());
            }
            Requirement::Exportable(name) => {
                return Err(format!("Cannot verify export of {name:?}").into());
            }
        }
    }
    Ok(())
}
