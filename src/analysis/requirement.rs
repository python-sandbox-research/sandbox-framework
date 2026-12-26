use crate::session::data_access::DataAccess;

/// An assumption that the session controller must verify before planning.
/// Requirements never grant access or add an input to the projection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Requirement {
    /// The name must already be bound in the session.
    Binding(String),
    /// The value at this path must have the given type.
    ValueType {
        target: DataAccess,
        expected: ValueType,
    },
    /// The controller must support checking and persisting this output.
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
