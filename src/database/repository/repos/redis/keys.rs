pub fn client(client_id: &str) -> String {
    format!("client:{client_id}")
}
pub fn id_by_cnpj(cnpj: &str) -> String {
    format!("client:cnpj:{cnpj}")
}
pub fn id_by_email(email: &str) -> String {
    format!("client:email:{email}")
}
pub fn id_by_activation_token(token: &str) -> String {
    format!("client:activation-token:{token}")
}
pub fn activation_token(client_id: &str) -> String {
    format!("client:activation-token-by-client:{client_id}")
}
pub fn id_by_reset_token(token: &str) -> String {
    format!("client:reset-token:{token}")
}
pub fn reset_token(client_id: &str) -> String {
    format!("client:reset-token-by-client:{client_id}")
}
pub fn id_by_refresh_token(token: &str) -> String {
    format!("client:refresh-token:{token}")
}
pub fn sessions(client_id: &str) -> String {
    format!("client:sessions:{client_id}")
}
pub fn blocklist(client_id: &str) -> String {
    format!("client:blocklist:{client_id}")
}
pub fn requests(client_id: &str) -> String {
    format!("client:requests:{client_id}")
}
pub fn subscription_final_datetime(client_id: &str) -> String {
    format!("client:subscription-final-datetime:{client_id}")
}
