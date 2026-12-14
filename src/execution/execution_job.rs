#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionJob {
    pub id: uuid::Uuid,
    pub session_id: String,
    pub step_number: i64,
    pub code: String,
    pub language: String,
    pub version: String,
}
