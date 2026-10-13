use validator::ValidationError;

use crate::domain::payloads::req::LoginRequest;

pub fn validate_password(password: &str) -> Result<(), ValidationError> {
    if password.chars().count() < 8 {
        return Err(ValidationError::new("password_too_short")
            .with_message("A senha deve ter no mínimo 8 caracteres".into()));
    }

    let has_upper = password.chars().any(|c| c.is_uppercase());
    let has_lower = password.chars().any(|c| c.is_lowercase());
    let has_digit = password.chars().any(|c| c.is_numeric());

    let has_special = password.chars().any(|c| !c.is_alphanumeric());

    match (has_upper, has_lower, has_digit, has_special) {
        (true, true, true, true) => Ok(()),
        _ => Err(ValidationError::new("invalid_password").with_message(
            "A senha deve conter letras maiúsculas, minúsculas, números e caracteres especiais (@$!%*?&)".into()
        )),
    }
}

pub fn validate_cnpj(raw: &str) -> Result<(), ValidationError> {
    let err = |msg: &'static str| ValidationError::new("invalid_cnpj").with_message(msg.into());

    if !raw
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '/' | '-' | ' '))
    {
        return Err(err("O CNPJ contém caracteres inválidos"));
    }

    let cnpj = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect::<String>();

    let b = cnpj.as_bytes();

    if b.len() != 14 {
        return Err(err("O CNPJ deve ter 14 caracteres"));
    }
    // 12 primeiros: letras ou números. 2 últimos (dígitos verificadores): números.
    if !b[12..].iter().all(u8::is_ascii_digit) {
        return Err(err("Os dois últimos caracteres do CNPJ devem ser números"));
    }
    if b.iter().all(|&x| x == b[0]) {
        return Err(err("O CNPJ não pode ter todos os caracteres iguais"));
    }

    // Soma ponderada módulo 11. Valor do caractere = ASCII - 48 ('0'..'9' => 0..9, 'A' => 17).
    let dv = |digits: &[u8], weights: &[u32]| -> u8 {
        let sum: u32 = digits
            .iter()
            .zip(weights)
            .map(|(&x, &w)| (u32::from(x) - 48) * w)
            .sum();
        let rem = sum % 11;
        if rem < 2 { 0 } else { (11 - rem) as u8 }
    };
    let d1 = dv(&b[..12], &[5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2]);
    let d2 = dv(&b[..13], &[6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2]);

    if b[12] - b'0' != d1 || b[13] - b'0' != d2 {
        return Err(err("O CNPJ é inválido"));
    }
    Ok(())
}

pub fn validate_email(raw: &str) -> Result<(), ValidationError> {
    let email = raw.trim().to_lowercase();
    if email.is_empty() {
        return Err(
            ValidationError::new("invalid_email").with_message(("O E-mail é inválido").into())
        );
    }

    if email.len() > 254 {
        return Err(
            ValidationError::new("invalid_email").with_message(("O E-mail é inválido").into())
        );
    }

    let parts: Vec<&str> = email.split('@').collect();
    if parts.len() != 2 {
        return Err(
            ValidationError::new("invalid_email").with_message(("O E-mail é inválido").into())
        );
    }

    let local = parts[0];
    let domain = parts[1];

    if local.is_empty() || domain.is_empty() {
        return Err(
            ValidationError::new("invalid_email").with_message(("O E-mail é inválido").into())
        );
    }

    if !domain.contains('.') || domain.starts_with('.') || domain.ends_with('.') {
        return Err(
            ValidationError::new("invalid_email").with_message(("O E-mail é inválido").into())
        );
    }

    if email.chars().any(|c| c.is_whitespace()) {
        return Err(
            ValidationError::new("invalid_email").with_message(("O E-mail é inválido").into())
        );
    }
    Ok(())
}

pub fn validate_keys(keys: &&(String, String)) -> Result<(), ValidationError> {
    if keys.0.is_empty() || keys.1.is_empty() {
        return Err(ValidationError::new("As chaves não podem estar vazias"));
    }
    Ok(())
}

pub fn validate_login(data: &LoginRequest) -> Result<(), ValidationError> {
    if data.cnpj.is_none() && data.email.is_none() {
        return Err(ValidationError::new("cnpj_or_email_required")
            .with_message("Informe ao menos o CNPJ ou o E-mail para realizar o login.".into()));
    }
    Ok(())
}
