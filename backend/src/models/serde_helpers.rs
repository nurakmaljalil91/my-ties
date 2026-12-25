use serde::{Deserialize, Deserializer};

/// Deserializes an optional nullable PATCH field:
/// - missing field -> `None` (do not modify)
/// - `null` -> `Some(None)` (clear field to NULL)
/// - value -> `Some(Some(v))` (update field to value)
pub fn double_option<'de, T, D>(de: D) -> Result<Option<Option<T>>, D::Error>
where
    T: Deserialize<'de>,
    D: Deserializer<'de>,
{
    Deserialize::deserialize(de).map(Some)
}
