use crate::files::file_mode::FileMode;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileRequest {
    pub path: PathBuf,
    pub mode: FileMode,
}
