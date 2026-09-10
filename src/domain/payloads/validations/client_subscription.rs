use chrono::Utc;
use validator::ValidationError;

use crate::domain::payloads::req::{ExtendSubscriptionRequest, SubscriptionRegisterRequest};

pub fn client_subscription_datetime_validator(
    req: &SubscriptionRegisterRequest,
) -> Result<(), ValidationError> {
    let now = Utc::now();

    let is_start_before_now = req.starts_at < now;
    let is_expires_before_or_equal_now = req.expires_at <= now;
    let is_expires_before_or_equal_start = req.expires_at <= req.starts_at;

    if is_start_before_now || is_expires_before_or_equal_now || is_expires_before_or_equal_start {
        let mut err = ValidationError::new("Datetime Error");
        err.message = Some("Datas invalidas".into());
        return Err(err);
    }

    Ok(())
}

pub fn client_extend_subscription_datetime_validator(
    req: &ExtendSubscriptionRequest,
) -> Result<(), ValidationError> {

    let now = Utc::now();
    let is_expires_before_or_equal_now = req.expires_at <= now;
    

    if is_expires_before_or_equal_now {
        let mut err = ValidationError::new("Datetime Error");
        err.message = Some("Datas invalidas".into());
        return Err(err);
    }

    Ok(())
}