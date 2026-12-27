pub use super::value_type::ValueType;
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
