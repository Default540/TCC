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

pub fn validate_cnpj(cnpj: &str) -> Result<(), ValidationError> {
    let digits: Vec<u32> = cnpj.chars().filter_map(|c| c.to_digit(10)).collect();

    if digits.len() != 14 {
        return Err(ValidationError::new("invalid_cnpj")
            .with_message("O CNPJ deve ter exatamente 14 dígitos".into()));
    }

    if digits.iter().all(|&d| d == digits[0]) {
        return Err(ValidationError::new("invalid_cnpj")
            .with_message("O CNPJ não pode ter todos os dígitos iguais".into()));
    }

    let calc_dv = |nums: &[u32], weights: &[u32]| -> u32 {
        let sum: u32 = nums.iter().zip(weights).map(|(&n, &w)| n * w).sum();
        let rem = sum % 11;
        if rem < 2 { 0 } else { 11 - rem }
    };

    let weights1 = [5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    if calc_dv(&digits[0..12], &weights1) != digits[12] {
        return Err(ValidationError::new("invalid_cnpj").with_message("O CNPJ é inválido".into()));
    }

    let weights2 = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    if calc_dv(&digits[0..13], &weights2) != digits[13] {
        return Err(ValidationError::new("invalid_cnpj").with_message("O CNPJ é inválido".into()));
    }

    Ok(())
}

pub fn validate_email(email: &str) -> Result<(), ValidationError> {
    if email.is_empty() {
        return Err(
            ValidationError::new("email_empty").with_message("Email não pode estar vazio".into())
        );
    }

    if email.len() > 254 {
        return Err(ValidationError::new("email_too_long")
            .with_message("O e-mail excede o limite máximo de 254 caracteres".into()));
    }

    let parts: Vec<&str> = email.split('@').collect();
    if parts.len() != 2 {
        return Err(ValidationError::new("email_invalid_format")
            .with_message("Formato de e-mail inválido.".into()));
    }

    let local = parts[0];
    let domain = parts[1];

    if local.is_empty() || domain.is_empty() {
        return Err(ValidationError::new("email_invalid_format")
            .with_message("A parte local ou o domínio não podem estar vazios.".into()));
    }

    if !domain.contains('.') || domain.starts_with('.') || domain.ends_with('.') {
        return Err(ValidationError::new("email_invalid_domain")
            .with_message("Domínio do e-mail inválido.".into()));
    }

    if email.chars().any(|c| c.is_whitespace()) {
        return Err(ValidationError::new("email_whitespace")
            .with_message("O e-mail não pode conter espaços em branco.".into()));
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
