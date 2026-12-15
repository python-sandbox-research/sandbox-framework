use crate::files::file_request::FileRequest;
use crate::session::data_access::DataAccess;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(default, deny_unknown_fields))]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AccessPolicy {
    pub read: Vec<DataAccess>,
    pub write: Vec<DataAccess>,
    pub files: Vec<FileRequest>,
}
