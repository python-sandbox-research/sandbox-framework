use crate::files::file_mode::FileMode;
use std::path::PathBuf;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileRequest {
    pub path: PathBuf,
    pub mode: FileMode,
}
