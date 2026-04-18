pub mod handlers;
pub mod middleware;
pub mod routes;

use actix_web::HttpResponse;
use serde::Serialize;
use std::sync::Arc;

use crate::application::{
    errors::AppError,
    use_cases::{
        order_use_cases::OrderUseCases,
        payment_use_cases::PaymentUseCases,
        product_use_cases::ProductUseCases,
        user_use_cases::UserUseCases,
        vendor_use_cases::VendorUseCases,
    },
};

// ── Application state wired into actix ───────────────────────────────────────

pub struct AppState {
    pub users:    Arc<UserUseCases>,
    pub vendors:  Arc<VendorUseCases>,
    pub products: Arc<ProductUseCases>,
    pub orders:   Arc<OrderUseCases>,
    pub payments: Arc<PaymentUseCases>,
}

// ── Uniform JSON error body ───────────────────────────────────────────────────

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

pub fn error_response(e: AppError) -> HttpResponse {
    let body = ErrorBody { error: e.to_string() };
    match e {
        AppError::NotFound(_)     => HttpResponse::NotFound().json(body),
        AppError::Validation(_)   => HttpResponse::BadRequest().json(body),
        AppError::Conflict(_)     => HttpResponse::Conflict().json(body),
        AppError::Unauthorised(_) => HttpResponse::Unauthorized().json(body),
        AppError::Forbidden(_)    => HttpResponse::Forbidden().json(body),
        AppError::Payment(_)      => HttpResponse::BadGateway().json(body),
        AppError::Internal(_)     => HttpResponse::InternalServerError().json(body),
    }
}

pub fn ok<T: Serialize>(data: T)      -> HttpResponse { HttpResponse::Ok().json(data) }
pub fn created<T: Serialize>(data: T) -> HttpResponse { HttpResponse::Created().json(data) }
