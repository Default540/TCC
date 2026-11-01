use std::env;
use std::sync::OnceLock;

use lettre::message::header::ContentType;
use lettre::transport::smtp::AsyncSmtpTransport;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncTransport, Message, Tokio1Executor};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MailError {
    #[error("Falha ao enviar o email: {0}")]
    Uninvited(String),

    #[error("{0}")]
    KeyLoad(String),

    #[error("Endereço de e-mail inválido: {0}")]
    InvalidAddress(#[from] lettre::address::AddressError),

    #[error("Falha ao montar a mensagem: {0}")]
    MessageBuild(#[from] lettre::error::Error),

    #[error("Falha no transporte SMTP: {0}")]
    SmtpConfig(#[from] lettre::transport::smtp::Error),

    #[error("Falha de E/S: {0}")]
    Io(#[from] std::io::Error),
}

pub struct MailConfig {
    pub app_url: String,
    pub from: String,
    pub service: String,
    pub password: String,
}

static MAIL_CONFIG: OnceLock<MailConfig> = OnceLock::new();

pub fn init_mail_config() -> Result<(), MailError> {
    if MAIL_CONFIG.get().is_some() {
        return Ok(());
    }

    let path = env::var("MAIL_PASSWORD_PATH")
        .map_err(|_| MailError::KeyLoad("MAIL_PASSWORD_PATH não definida".into()))?;

    let raw = std::fs::read_to_string(&path)
        .map_err(|e| MailError::KeyLoad(format!("Falha ao ler senha de e-mail em {path}: {e}")))?;

    let config = MailConfig {
        app_url: env::var("APP_URL")
            .map_err(|_| MailError::KeyLoad("APP_URL não definida".into()))?,
        from: env::var("MAIL_FROM")
            .map_err(|_| MailError::KeyLoad("MAIL_FROM não definida".into()))?,
        service: env::var("MAIL_SERVICE")
            .map_err(|_| MailError::KeyLoad("MAIL_SERVICE não definida".into()))?,
        password: raw.trim().to_string(),
    };

    MAIL_CONFIG
        .set(config)
        .map_err(|_| MailError::KeyLoad("Mail config já inicializada".into()))
}

fn mail_config() -> &'static MailConfig {
    MAIL_CONFIG
        .get()
        .expect("init_mail_config() precisa rodar antes de enviar e-mail")
}

pub async fn send_mail(to: String, subject: String, body: String) -> Result<(), MailError> {
    let config = mail_config();
    let email = Message::builder()
        .from(config.from.parse()?)
        .to(to.parse()?)
        .subject(subject)
        .header(ContentType::TEXT_HTML)
        .body(body)?;

    let mailer: AsyncSmtpTransport<Tokio1Executor> = if config.service == "mailpit" {
        AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous("host.docker.internal")
            .port(1025)
            .build()
    } else {
        let creds = Credentials::new(config.from.clone(), config.password.clone());
        AsyncSmtpTransport::<Tokio1Executor>::relay(&config.service)?
            .credentials(creds)
            .build()
    };

    mailer.send(email).await.map_err(MailError::SmtpConfig)?;
    Ok(())
}

pub fn activation_link(token: String) -> String {
    format!("{}/clients/active?token={}", mail_config().app_url, token)
}

pub fn reset_password_link(token: String) -> String {
    format!(
        "{}/clients/me/reset-password?token={}",
        mail_config().app_url,
        token
    )
}

pub fn activation_body(link: String) -> String {
    format!(
        r#"
        <div style="font-family: Arial, sans-serif; color: #333;">
            <h2>Bem-vindo ao nosso sistema!</h2>
            <p>Para ativar sua conta e começar a usar, por favor clique no botão abaixo:</p>
            <p style="margin: 20px 0;">
                <a href="{}" style="background-color: #4CAF50; color: white; padding: 10px 20px; text-decoration: none; border-radius: 5px; font-weight: bold;">
                    Ativar Minha Conta
                </a>
            </p>
            <p>Se o botão não funcionar, copie e cole o link abaixo no seu navegador:</p>
            <p><a href="{}">{}</a></p>
            <p><small>Se você não solicitou isso, por favor ignore este e-mail.</small></p>
        </div>
        "#,
        link, link, link
    )
}

pub fn reset_password_body(link: String) -> String {
    format!(
        r#"
        <div style="font-family: Arial, sans-serif; color: #333;">
            <h2>Redefinição de Senha</h2>
            <p>Para redefinir sua senha, por favor clique no botão abaixo:</p>
            <p style="margin: 20px 0;">
                <a href="{}" style="background-color: #4CAF50; color: white; padding: 10px 20px; text-decoration: none; border-radius: 5px; font-weight: bold;">
                    Redefinir Minha Senha
                </a>
            </p>
            <p>Se o botão não funcionar, copie e cole o link abaixo no seu navegador:</p>
            <p><a href="{}">{}</a></p>
            <p><small>Se você não solicitou isso, por favor ignore este e-mail.</small></p>
        </div>
        "#,
        link, link, link
    )
}
