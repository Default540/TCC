use serde::Deserialize;

use crate::domain::shared::{normalize_cnpj, normalize_email};

pub fn deserialize_normalized_cnpj<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<String, D::Error> {
    Ok(normalize_cnpj(&String::deserialize(d)?))
}

pub fn deserialize_normalized_opt_cnpj<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<String>, D::Error> {
    Ok(Option::<String>::deserialize(d)?.map(|s| normalize_cnpj(&s)))
}

pub fn deserialize_normalized_email<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<String, D::Error> {
    let s = String::deserialize(d)?;
    Ok(normalize_email(&s))
}

pub fn deserialize_normalized_opt_email<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<String>, D::Error> {
    let opt = Option::<String>::deserialize(d)?;
    Ok(opt.map(|s| normalize_email(&s)))
}
