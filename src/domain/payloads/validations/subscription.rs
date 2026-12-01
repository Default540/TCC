use chrono::Utc;
use validator::ValidationError;

use crate::domain::payloads::req::{ExtendSubscriptionRequest, SubscriptionRegisterRequest};

pub fn client_subscription_datetime_validator(
    req: &SubscriptionRegisterRequest,
) -> Result<(), ValidationError> {
    let now = Utc::now();
    let starts_at;

    if req.starts_at.is_none() {
        starts_at = now;
    }else {
        starts_at = req.starts_at.unwrap();
    }

    let is_start_before_now = starts_at < now;
    let is_expires_before_or_equal_now = req.expires_at <= now;
    let is_expires_before_or_equal_start = req.expires_at <= starts_at;

    if is_start_before_now || is_expires_before_or_equal_now || is_expires_before_or_equal_start {
        return Err(ValidationError::new("Datetime Error").with_message("Datas invalidas".into()));
    }

    Ok(())
}

pub fn client_extend_subscription_datetime_validator(
    req: &ExtendSubscriptionRequest,
) -> Result<(), ValidationError> {
    let now = Utc::now();
    let is_expires_before_or_equal_now = req.expires_at <= now;

    if is_expires_before_or_equal_now {
        return Err(ValidationError::new("Datetime Error").with_message("Datas invalidas".into()));
    }

    Ok(())
}
