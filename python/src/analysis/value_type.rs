use pyo3::PyResult;
use pyo3::exceptions::PyValueError;
use sandbox_framework::analysis::requirement::ValueType;

pub fn parse_value_type(name: &str) -> PyResult<ValueType> {
    Ok(match name {
        "none" => ValueType::None,
        "bool" => ValueType::Bool,
        "integer" | "int" => ValueType::Integer,
        "float" => ValueType::Float,
        "complex" => ValueType::Complex,
        "string" | "str" => ValueType::String,
        "bytes" => ValueType::Bytes,
        "bytearray" => ValueType::ByteArray,
        "memoryview" => ValueType::MemoryView,
        "list" => ValueType::List,
        "tuple" => ValueType::Tuple,
        "range" => ValueType::Range,
        "slice" => ValueType::Slice,
        "dictionary" | "dict" => ValueType::Dictionary,
        "frozendict" => ValueType::FrozenDictionary,
        "set" => ValueType::Set,
        "frozenset" => ValueType::FrozenSet,
        "enumerate" => ValueType::Enumerate,
        "filter" => ValueType::Filter,
        "map" => ValueType::Map,
        "reversed" => ValueType::Reversed,
        "zip" => ValueType::Zip,
        "object" => ValueType::Object,
        "type" => ValueType::Type,
        "super" => ValueType::Super,
        "property" => ValueType::Property,
        "classmethod" => ValueType::ClassMethod,
        "staticmethod" => ValueType::StaticMethod,
        "ellipsis" => ValueType::Ellipsis,
        "not_implemented" => ValueType::NotImplemented,
        "sentinel" => ValueType::Sentinel,
        _ => return Err(PyValueError::new_err(format!("Invalid value type {name}"))),
    })
}
