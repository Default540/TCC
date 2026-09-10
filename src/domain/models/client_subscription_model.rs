use crate::database::repository::entities::client_subscription_entity::Subscription as SubscriptionEntity;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone)]
pub struct Subscription {
    pub client_id: String,
    pub starts_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

impl From<SubscriptionEntity> for Subscription {
    fn from(entity: SubscriptionEntity) -> Self {
        Self {
            client_id: entity.client_id,
            starts_at: entity.starts_at,
            expires_at: entity.expires_at,
        }
    }
}
