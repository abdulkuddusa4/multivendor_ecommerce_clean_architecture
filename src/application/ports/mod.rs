use async_trait::async_trait;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::application::errors::AppError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentIntentResult {
    pub id:            String,
    pub client_secret: Option<String>,
    pub status:        String,
    pub amount:        i64, // stripe uses cents
}

#[async_trait]
pub trait PaymentGateway: Send + Sync {
    /// Create a new PaymentIntent. Amount is in the major currency unit (e.g. USD dollars).
    async fn create_payment_intent(
        &self,
        amount:   Decimal,
        currency: &str,
        metadata: HashMap<String, String>,
    ) -> Result<PaymentIntentResult, AppError>;

    /// Retrieve an existing PaymentIntent from Stripe.
    async fn get_payment_intent(&self, intent_id: &str) -> Result<PaymentIntentResult, AppError>;

    /// Cancel a PaymentIntent.
    async fn cancel_payment_intent(&self, intent_id: &str) -> Result<(), AppError>;

    /// Verify and parse an incoming Stripe webhook payload.
    /// Returns (event_type, payment_intent_id, status).
    async fn construct_webhook_event(
        &self,
        payload:   &[u8],
        signature: &str,
    ) -> Result<(String, String, String), AppError>;
}
