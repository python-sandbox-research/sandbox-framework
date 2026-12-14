use std::collections::BTreeMap;

/// Opaque serialized values by variable name. Language adapters own the encoding;
/// dictionary ordering belongs to each value, not this map.
pub type SessionState = BTreeMap<String, Vec<u8>>;
