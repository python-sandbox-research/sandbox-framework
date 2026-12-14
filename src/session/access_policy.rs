use crate::files::file_request::FileRequest;
use crate::session::data_access::DataAccess;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AccessPolicy {
    pub read: Vec<DataAccess>,
    pub write: Vec<DataAccess>,
    pub files: Vec<FileRequest>,
}
