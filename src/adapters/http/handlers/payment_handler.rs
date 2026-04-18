use actix_web::{web, HttpRequest, HttpResponse};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    adapters::http::{error_response, ok, AppState},
    adapters::http::middleware::auth::AuthenticatedUser,
    application::errors::AppError,
};

#[derive(Deserialize)]
pub struct InitiatePaymentBody {
    pub currency: Option<String>,
}

/// POST /api/v1/orders/{id}/pay
/// Creates a Stripe PaymentIntent and returns the client_secret
/// for the frontend to complete payment with Stripe.js.
pub async fn initiate_payment(
    state: web::Data<AppState>,
    auth:  AuthenticatedUser,
    path:  web::Path<Uuid>,
    body:  web::Json<InitiatePaymentBody>,
) -> HttpResponse {
    let currency = body.currency.clone().unwrap_or_else(|| "usd".to_string());
    match state
        .payments
        .initiate_payment(path.into_inner(), auth.id(), &currency)
        .await
    {
        Ok(resp) => ok(resp),
        Err(e)   => error_response(e),
    }
}

/// GET /api/v1/orders/{id}/payment
pub async fn get_order_payment(
    state: web::Data<AppState>,
    auth:  AuthenticatedUser,
    path:  web::Path<Uuid>,
) -> HttpResponse {
    match state
        .payments
        .get_by_order(path.into_inner(), auth.id(), auth.is_admin())
        .await
    {
        Ok(resp) => ok(resp),
        Err(e)   => error_response(e),
    }
}

/// POST /api/v1/webhooks/stripe
/// Receives Stripe webhook events (payment_intent.succeeded, etc.).
/// No JWT auth — uses Stripe-Signature header instead.
pub async fn stripe_webhook(
    req:   HttpRequest,
    state: web::Data<AppState>,
    body:  web::Bytes,
) -> HttpResponse {
    let signature = req
        .headers()
        .get("Stripe-Signature")
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);

    let Some(sig) = signature else {
        return error_response(AppError::Payment("Missing Stripe-Signature header".to_string()));
    };

    match state.payments.handle_webhook(&body, &sig).await {
        Ok(()) => HttpResponse::Ok().json(serde_json::json!({"received": true})),
        Err(e) => error_response(e),
    }
}
