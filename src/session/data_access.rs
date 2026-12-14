#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DataAccess {
    Variable(String),
    DictionaryKey { variable: String, key: String },
}
