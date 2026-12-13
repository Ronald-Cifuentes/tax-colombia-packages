use serde::de::Error;
use serde::{Deserialize, Deserializer};

#[cfg(test)]
mod tests;

pub(crate) fn list<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Vec<T>, D::Error> {
    Option::<Vec<T>>::deserialize(deserializer).map(Option::unwrap_or_default)
}

pub(crate) fn single<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    let mut items = list(deserializer)?;
    if items.len() > 1 {
        return Err(D::Error::invalid_length(items.len(), &"at most one item"));
    }
    Ok(items.pop())
}
