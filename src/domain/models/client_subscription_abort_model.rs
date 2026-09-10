use crate::database::repository::entities::client_subscription_abort_entity::Abort as AbortEntity;
use chrono::{DateTime, Utc};

pub struct Abort {
    pub client_subscription_id: String,
    pub abort_at: DateTime<Utc>,
    pub closed_at: Option<DateTime<Utc>>,
}

impl Abort {
    pub fn open(client_subscription_id: String, abort_at: DateTime<Utc>) -> Self {
        Self {
            client_subscription_id,
            abort_at,
            closed_at: None,
        }
    }

    pub fn closed(
        client_subscription_id: String,
        abort_at: DateTime<Utc>,
        closed_at: DateTime<Utc>,
    ) -> Self {
        Self {
            client_subscription_id,
            abort_at,
            closed_at: Some(closed_at),
        }
    }
}

impl From<AbortEntity> for Abort {
    fn from(entity: AbortEntity) -> Self {
        Self {
            client_subscription_id: entity.client_subscription_id,
            abort_at: entity.abort_at,
            closed_at: entity.closed_at,
        }
    }
}
