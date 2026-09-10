use chrono::{DateTime, Utc};

pub struct Abort {
    pub id: String,
    pub client_subscription_id: String,
    pub abort_at: DateTime<Utc>,
    pub closed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}
