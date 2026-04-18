use async_trait::async_trait;
use hmac::{Hmac, Mac};
use rust_decimal::Decimal;
use serde::Deserialize;
use sha2::Sha256;
use std::collections::HashMap;

use crate::application::{errors::AppError, ports::{PaymentGateway, PaymentIntentResult}};

pub struct StripeGateway {
    secret_key:     String,
    webhook_secret: String,
    client:         reqwest::Client,
}

impl StripeGateway {
    pub fn new(secret_key: String, webhook_secret: String) -> Self {
        Self {
            secret_key,
            webhook_secret,
            client: reqwest::Client::new(),
        }
    }

    fn stripe_amount(amount: Decimal) -> i64 {
        // Convert decimal dollars → integer cents
        (amount * Decimal::from(100))
            .round()
            .try_into()
            .unwrap_or(0)
    }
}


#[derive(Debug, Deserialize)]
struct StripePaymentIntent {
    id:            String,
    client_secret: Option<String>,
    status:        String,
    amount:        i64,
}

#[derive(Debug, Deserialize)]
struct StripeError {
    error: StripeErrorBody,
}

#[derive(Debug, Deserialize)]
struct StripeErrorBody {
    message: String,
}

#[derive(Debug, Deserialize)]
struct StripeWebhookEvent {
    #[serde(rename = "type")]
    event_type: String,
    data:       StripeWebhookData,
}

#[derive(Debug, Deserialize)]
struct StripeWebhookData {
    object: StripePaymentIntent,
}


async fn parse_stripe_response<T: for<'de> Deserialize<'de>>(
    response: reqwest::Response,
) -> Result<T, AppError> {
    let status = response.status();
    let body   = response.text().await.map_err(|e| AppError::Payment(e.to_string()))?;

    if status.is_success() {
        serde_json::from_str::<T>(&body)
            .map_err(|e| AppError::Payment(format!("Failed to parse Stripe response: {e}")))
    } else {
        let err = serde_json::from_str::<StripeError>(&body)
            .map(|e| e.error.message)
            .unwrap_or_else(|_| body);
        Err(AppError::Payment(format!("Stripe error {status}: {err}")))
    }
}


#[async_trait]
impl PaymentGateway for StripeGateway {
    async fn create_payment_intent(
        &self,
        amount:   Decimal,
        currency: &str,
        metadata: HashMap<String, String>,
    ) -> Result<PaymentIntentResult, AppError> {
        let stripe_amount = Self::stripe_amount(amount);

        let mut params: Vec<(String, String)> = vec![
            ("amount".to_string(),                  stripe_amount.to_string()),
            ("currency".to_string(),                currency.to_lowercase()),
            ("payment_method_types[]".to_string(),  "card".to_string()),
        ];

        for (k, v) in &metadata {
            params.push((format!("metadata[{k}]"), v.clone()));
        }

        let resp = self
            .client
            .post("https://api.stripe.com/v1/payment_intents")
            .basic_auth(&self.secret_key, Option::<&str>::None)
            .form(&params)
            .send()
            .await
            .map_err(|e| AppError::Payment(format!("Stripe request failed: {e}")))?;

        let intent: StripePaymentIntent = parse_stripe_response(resp).await?;

        Ok(PaymentIntentResult {
            id:            intent.id,
            client_secret: intent.client_secret,
            status:        intent.status,
            amount:        intent.amount,
        })
    }

    async fn get_payment_intent(&self, intent_id: &str) -> Result<PaymentIntentResult, AppError> {
        let url  = format!("https://api.stripe.com/v1/payment_intents/{intent_id}");
        let resp = self
            .client
            .get(&url)
            .basic_auth(&self.secret_key, Option::<&str>::None)
            .send()
            .await
            .map_err(|e| AppError::Payment(format!("Stripe request failed: {e}")))?;

        let intent: StripePaymentIntent = parse_stripe_response(resp).await?;

        Ok(PaymentIntentResult {
            id:            intent.id,
            client_secret: intent.client_secret,
            status:        intent.status,
            amount:        intent.amount,
        })
    }

    async fn cancel_payment_intent(&self, intent_id: &str) -> Result<(), AppError> {
        let url  = format!("https://api.stripe.com/v1/payment_intents/{intent_id}/cancel");
        let resp = self
            .client
            .post(&url)
            .basic_auth(&self.secret_key, Option::<&str>::None)
            .send()
            .await
            .map_err(|e| AppError::Payment(format!("Stripe request failed: {e}")))?;

        parse_stripe_response::<StripePaymentIntent>(resp).await?;
        Ok(())
    }

    /// Verifies the `Stripe-Signature` header using HMAC-SHA256 and returns
    /// `(event_type, payment_intent_id, status)`.
    async fn construct_webhook_event(
        &self,
        payload:   &[u8],
        signature: &str,
    ) -> Result<(String, String, String), AppError> {
        // Parse timestamp and v1 signatures from header
        // Format: t=<timestamp>,v1=<sig1>,v1=<sig2>,...
        let mut timestamp = None::<&str>;
        let mut v1_sigs   = Vec::<&str>::new();

        for part in signature.split(',') {
            if let Some(t) = part.strip_prefix("t=") { timestamp = Some(t); }
            if let Some(s) = part.strip_prefix("v1=") { v1_sigs.push(s); }
        }

        let timestamp = timestamp
            .ok_or_else(|| AppError::Payment("Missing timestamp in Stripe-Signature".to_string()))?;

        // Compute expected signature
        let signed_payload = format!("{timestamp}.{}", std::str::from_utf8(payload).unwrap_or(""));

        type HmacSha256 = Hmac<Sha256>;
        let mut mac = HmacSha256::new_from_slice(self.webhook_secret.as_bytes())
            .map_err(|_| AppError::Payment("Invalid webhook secret".to_string()))?;
        mac.update(signed_payload.as_bytes());
        let computed = hex::encode(mac.finalize().into_bytes());

        let valid = v1_sigs.iter().any(|sig| *sig == computed.as_str());
        if !valid {
            return Err(AppError::Payment("Webhook signature verification failed".to_string()));
        }

        // Parse the event JSON
        let event: StripeWebhookEvent = serde_json::from_slice(payload)
            .map_err(|e| AppError::Payment(format!("Failed to parse webhook payload: {e}")))?;

        Ok((
            event.event_type,
            event.data.object.id,
            event.data.object.status,
        ))
    }
}
