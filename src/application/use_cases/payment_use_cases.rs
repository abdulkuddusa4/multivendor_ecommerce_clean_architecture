use std::{collections::HashMap, sync::Arc};
use uuid::Uuid;

use crate::{
    application::{
        dtos::PaymentResponse,
        errors::AppError,
        ports::PaymentGateway,
    },
    domain::{
        entities::{
            order::OrderStatus,
            payment::{Payment, PaymentStatus},
        },
        repositories::{OrderRepository, PaymentRepository},
    },
};

pub struct PaymentUseCases {
    pub payment_repo: Arc<dyn PaymentRepository>,
    pub order_repo:   Arc<dyn OrderRepository>,
    pub gateway:      Arc<dyn PaymentGateway>,
}

impl PaymentUseCases {
    pub fn new(
        payment_repo: Arc<dyn PaymentRepository>,
        order_repo:   Arc<dyn OrderRepository>,
        gateway:      Arc<dyn PaymentGateway>,
    ) -> Self {
        Self { payment_repo, order_repo, gateway }
    }

    /// Called when the customer is ready to pay — creates a Stripe PaymentIntent
    /// and returns the client_secret so the frontend can complete payment.
    pub async fn initiate_payment(
        &self,
        order_id:    Uuid,
        customer_id: Uuid,
        currency:    &str,
    ) -> Result<PaymentResponse, AppError> {
        let mut order = self
            .order_repo
            .find_by_id(order_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Order {order_id} not found")))?;

        if order.customer_id != customer_id {
            return Err(AppError::Forbidden("Access denied".to_string()));
        }
        if order.status != OrderStatus::Pending {
            return Err(AppError::Validation(
                "Payment can only be initiated for pending orders".to_string(),
            ));
        }
        // Prevent double-payment
        if self.payment_repo.find_by_order_id(order_id).await?.is_some() {
            return Err(AppError::Conflict("Payment already initiated for this order".to_string()));
        }

        let mut metadata = HashMap::new();
        metadata.insert("order_id".to_string(), order_id.to_string());
        metadata.insert("customer_id".to_string(), customer_id.to_string());

        let intent = self
            .gateway
            .create_payment_intent(order.total_amount, currency, metadata)
            .await?;

        // Update order with intent ID and move to PaymentProcessing
        order.stripe_payment_intent_id = Some(intent.id.clone());
        order.status     = OrderStatus::PaymentProcessing;
        order.updated_at = chrono::Utc::now();
        self.order_repo.update(&order).await?;

        let payment = Payment::new(
            Uuid::new_v4(),
            order_id,
            intent.id,
            intent.client_secret.clone(),
            order.total_amount,
            currency.to_string(),
        );
        let saved = self.payment_repo.save(&payment).await?;
        Ok(to_response(saved))
    }

    pub async fn get_by_order(&self, order_id: Uuid, requester_id: Uuid, is_admin: bool) -> Result<PaymentResponse, AppError> {
        let order = self
            .order_repo
            .find_by_id(order_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Order {order_id} not found")))?;

        if !is_admin && order.customer_id != requester_id {
            return Err(AppError::Forbidden("Access denied".to_string()));
        }

        let payment = self
            .payment_repo
            .find_by_order_id(order_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("No payment found for order {order_id}")))?;

        Ok(to_response(payment))
    }

    /// Stripe webhook handler — verifies signature, updates payment & order status.
    pub async fn handle_webhook(
        &self,
        payload:   &[u8],
        signature: &str,
    ) -> Result<(), AppError> {
        let (event_type, intent_id, stripe_status) = self
            .gateway
            .construct_webhook_event(payload, signature)
            .await?;

        tracing::info!("Stripe webhook: {} for intent {}", event_type, intent_id);

        let mut payment = match self.payment_repo.find_by_stripe_intent_id(&intent_id).await? {
            Some(p) => p,
            None => {
                tracing::warn!("No payment found for intent {}", intent_id);
                return Ok(());
            }
        };

        let (new_payment_status, new_order_status) = match event_type.as_str() {
            "payment_intent.succeeded" => (PaymentStatus::Succeeded, Some(OrderStatus::Paid)),
            "payment_intent.payment_failed" => (PaymentStatus::Failed, Some(OrderStatus::Pending)),
            "payment_intent.canceled" => (PaymentStatus::Cancelled, Some(OrderStatus::Cancelled)),
            _ => {
                tracing::debug!("Unhandled Stripe event: {}", event_type);
                return Ok(());
            }
        };

        let _ = stripe_status; // already using event_type above

        payment.status     = new_payment_status;
        payment.updated_at = chrono::Utc::now();
        self.payment_repo.update(&payment).await?;

        if let Some(order_status) = new_order_status {
            if let Some(mut order) = self.order_repo.find_by_id(payment.order_id).await? {
                order.status     = order_status;
                order.updated_at = chrono::Utc::now();
                self.order_repo.update(&order).await?;
            }
        }

        Ok(())
    }
}

fn to_response(p: Payment) -> PaymentResponse {
    PaymentResponse {
        id:                       p.id,
        order_id:                 p.order_id,
        stripe_payment_intent_id: p.stripe_payment_intent_id,
        client_secret:            p.client_secret,
        amount:                   p.amount,
        currency:                 p.currency,
        status:                   p.status.to_string(),
    }
}
