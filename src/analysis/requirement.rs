use crate::session::data_access::DataAccess;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Requirement {
    Binding(String),
    ValueType {
        target: DataAccess,
        expected: ValueType,
    },
    Exportable(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ValueType {
    None,
    Bool,
    Integer,
    Float,
    String,
    Bytes,
    Dictionary,
}
