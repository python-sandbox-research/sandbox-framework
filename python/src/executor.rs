use pyo3::prelude::*;
use sandbox_framework::error::Error;
use sandbox_framework::execution::execution_job::ExecutionJob;
use sandbox_framework::execution::execution_plan::ExecutionPlan;
use sandbox_framework::execution::execution_result::ExecutionResult;
use sandbox_framework::execution::executor::Executor;
use sandbox_framework::files::file_mode::FileMode;
use sandbox_framework::session::data_access::DataAccess;
use sandbox_framework::session::session_controller::SessionController;

pub struct PythonExecutor {
    pub run: Py<PyAny>,
}

fn names(access: &[DataAccess]) -> Vec<&str> {
    access
        .iter()
        .filter_map(|item| match item {
            DataAccess::Variable(name) => Some(name.as_str()),
            DataAccess::DictionaryKey { .. } => None,
        })
        .collect()
}

impl Executor for PythonExecutor {
    async fn execute(
        &self,
        _: &ExecutionJob,
        plan: &ExecutionPlan,
        _: &impl SessionController,
    ) -> Result<ExecutionResult, Error> {
        let files: Vec<_> = plan
            .policy
            .files
            .iter()
            .map(|request| {
                let mode = match request.mode {
                    FileMode::Read => "read",
                    FileMode::Write => "write",
                    FileMode::ReadWrite => "read_write",
                };
                (request.path.to_string_lossy().into_owned(), mode)
            })
            .collect();
        Python::attach(|py| {
            let result = self.run.bind(py).call1((
                &plan.projection,
                names(&plan.policy.read),
                names(&plan.policy.write),
                files,
            ))?;
            Ok(ExecutionResult {
                stdout: result.getattr("stdout")?.extract()?,
                stderr: result.getattr("stderr")?.extract()?,
                exit_code: result.getattr("exit_code")?.extract()?,
                projection: result.getattr("projection")?.extract()?,
                retained_keys: result.getattr("retained_keys")?.extract()?,
            })
        })
    }
}
