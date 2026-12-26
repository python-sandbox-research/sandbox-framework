use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use sandbox_framework::error::Error;
use sandbox_framework::files::file_mode::FileMode;
use sandbox_framework::files::file_request::FileRequest;
use sandbox_framework::session::access_policy::AccessPolicy;
use sandbox_framework::session::data_access::DataAccess;
use sandbox_framework::session::session_context::SessionContext;
use sandbox_framework::session::session_repository::SessionRepository;
use sandbox_framework::session::session_state::SessionState;

#[derive(FromPyObject)]
struct Policy {
    read: Vec<String>,
    write: Vec<String>,
    files: Vec<(String, String)>,
}

#[derive(FromPyObject)]
pub struct Context {
    state: SessionState,
    permissions: Policy,
}

pub fn variables(names: Vec<String>) -> Vec<DataAccess> {
    names.into_iter().map(DataAccess::Variable).collect()
}

pub fn files(requests: Vec<(String, String)>) -> PyResult<Vec<FileRequest>> {
    requests
        .into_iter()
        .map(|(path, mode)| {
            let mode = match mode.as_str() {
                "read" => FileMode::Read,
                "write" => FileMode::Write,
                "read_write" => FileMode::ReadWrite,
                _ => return Err(PyValueError::new_err(format!("Invalid file mode {mode}"))),
            };
            Ok(FileRequest {
                path: path.into(),
                mode,
            })
        })
        .collect()
}

impl Context {
    pub fn into_session(self) -> PyResult<SessionContext> {
        Ok(SessionContext {
            state: self.state,
            permissions: AccessPolicy {
                read: variables(self.permissions.read),
                write: variables(self.permissions.write),
                files: files(self.permissions.files)?,
            },
        })
    }
}

pub struct Session {
    pub original: SessionContext,
    pub saved: Option<SessionState>,
}

impl SessionRepository for Session {
    async fn load(&mut self, _: &str) -> Result<Option<SessionContext>, Error> {
        Ok(Some(std::mem::take(&mut self.original)))
    }

    async fn save(&mut self, _: &str, session: &SessionContext) -> Result<(), Error> {
        self.saved = Some(session.state.clone());
        Ok(())
    }
}
