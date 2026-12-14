use crate::files::file_request::FileRequest;
use crate::session::data_access::DataAccess;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AnalysisResult {
    pub inputs: Vec<DataAccess>,
    pub writes: Vec<DataAccess>,
    pub files: Vec<FileRequest>,
}
