use chrono::{DateTime, Utc};

pub struct Subscription {
    pub client_id: String,
    pub starts_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}
