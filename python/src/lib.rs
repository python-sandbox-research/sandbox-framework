mod executor;
mod session;

use executor::PythonExecutor;
use pyo3::exceptions::PyPermissionError;
use pyo3::prelude::*;
use sandbox_framework::analysis::analysis_result::AnalysisResult;
use sandbox_framework::analysis::code_analyzer::CodeAnalyzer;
use sandbox_framework::code::source_code::SourceCode;
use sandbox_framework::execution::execution_job::ExecutionJob;
use sandbox_framework::sandbox;
use sandbox_framework::session::session_state::SessionState;
use sandbox_framework::session::state_controller::StateController;
use session::{Session, files, variables};

#[derive(FromPyObject)]
struct Job {
    id: uuid::Uuid,
    session_id: String,
    step_number: i64,
    language: String,
    version: String,
    code: String,
}

#[derive(FromPyObject)]
struct Analysis {
    inputs: Vec<String>,
    writes: Vec<String>,
    files: Vec<(String, String)>,
}

#[pyfunction]
fn execute(
    job: Job,
    run: Py<PyAny>,
    context: session::Context,
    analysis: Analysis,
) -> PyResult<Option<SessionState>> {
    let mut session = Session {
        original: context.into_session()?,
        saved: None,
    };
    let analyzer = CodeAnalyzer {
        analysis: AnalysisResult {
            inputs: variables(analysis.inputs),
            writes: variables(analysis.writes),
            files: files(analysis.files)?,
        },
    };
    let job = ExecutionJob {
        id: job.id,
        session_id: job.session_id,
        step_number: job.step_number,
        code: SourceCode {
            language: job.language,
            version: job.version,
            text: job.code,
        },
    };
    let pipeline = sandbox(analyzer, StateController, PythonExecutor { run });
    futures_executor::block_on(pipeline.execute(&mut session, &job)).map_err(
        |error| match error.downcast::<PyErr>() {
            Ok(error) => *error,
            Err(error) => PyPermissionError::new_err(error.to_string()),
        },
    )?;
    Ok(session.saved)
}

#[pymodule]
fn _native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(execute, module)?)
}
