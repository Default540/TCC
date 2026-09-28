use validator::ValidationError;

pub fn validate_hex(value: &str) -> Result<(), ValidationError> {
    if value.is_empty() || value.len() % 2 != 0 || !value.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(ValidationError::new("invalid_hex")
            .with_message("O valor deve ser uma string hexadecimal válida".into()));
    }
    Ok(())
}
