use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum PaymentStatus {
    Pending,
    Processing,
    Succeeded,
    Failed,
    Cancelled,
    Refunded,
}

impl std::fmt::Display for PaymentStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PaymentStatus::Pending    => write!(f, "pending"),
            PaymentStatus::Processing => write!(f, "processing"),
            PaymentStatus::Succeeded  => write!(f, "succeeded"),
            PaymentStatus::Failed     => write!(f, "failed"),
            PaymentStatus::Cancelled  => write!(f, "cancelled"),
            PaymentStatus::Refunded   => write!(f, "refunded"),
        }
    }
}

impl TryFrom<String> for PaymentStatus {
    type Error = String;
    fn try_from(s: String) -> Result<Self, Self::Error> {
        match s.as_str() {
            "pending"    => Ok(PaymentStatus::Pending),
            "processing" => Ok(PaymentStatus::Processing),
            "succeeded"  => Ok(PaymentStatus::Succeeded),
            "failed"     => Ok(PaymentStatus::Failed),
            "cancelled"  => Ok(PaymentStatus::Cancelled),
            "refunded"   => Ok(PaymentStatus::Refunded),
            other        => Err(format!("Unknown payment status: {other}")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Payment {
    pub id:                       Uuid,
    pub order_id:                 Uuid,
    pub stripe_payment_intent_id: String,
    pub client_secret:            Option<String>,
    pub amount:                   Decimal,
    pub currency:                 String,
    pub status:                   PaymentStatus,
    pub created_at:               DateTime<Utc>,
    pub updated_at:               DateTime<Utc>,
}

impl Payment {
    pub fn new(
        id:                       Uuid,
        order_id:                 Uuid,
        stripe_payment_intent_id: String,
        client_secret:            Option<String>,
        amount:                   Decimal,
        currency:                 String,
    ) -> Self {
        let now = Utc::now();
        Self {
            id,
            order_id,
            stripe_payment_intent_id,
            client_secret,
            amount,
            currency,
            status: PaymentStatus::Pending,
            created_at: now,
            updated_at: now,
        }
    }
}
