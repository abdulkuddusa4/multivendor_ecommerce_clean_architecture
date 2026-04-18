use actix_web::{web, HttpResponse};
use uuid::Uuid;
use validator::Validate;

use crate::{
    adapters::http::{created, error_response, ok, AppState},
    adapters::http::middleware::auth::AuthenticatedUser,
    application::dtos::{CreateOrderDto, PaginationParams},
};

/// POST /api/v1/orders
pub async fn create_order(
    state: web::Data<AppState>,
    auth:  AuthenticatedUser,
    body:  web::Json<CreateOrderDto>,
) -> HttpResponse {
    if let Err(e) = body.validate() {
        return HttpResponse::BadRequest().json(e);
    }
    match state.orders.create(auth.id(), body.into_inner()).await {
        Ok(resp) => created(resp),
        Err(e)   => error_response(e),
    }
}

/// GET /api/v1/orders
pub async fn list_my_orders(
    state:  web::Data<AppState>,
    auth:   AuthenticatedUser,
    params: web::Query<PaginationParams>,
) -> HttpResponse {
    match state.orders.list_by_customer(auth.id(), params.page(), params.per_page()).await {
        Ok(resp) => ok(resp),
        Err(e)   => error_response(e),
    }
}

/// GET /api/v1/orders/{id}
pub async fn get_order(
    state: web::Data<AppState>,
    auth:  AuthenticatedUser,
    path:  web::Path<Uuid>,
) -> HttpResponse {
    match state.orders.get(path.into_inner(), auth.id(), auth.is_admin()).await {
        Ok(resp) => ok(resp),
        Err(e)   => error_response(e),
    }
}

/// POST /api/v1/orders/{id}/cancel
pub async fn cancel_order(
    state: web::Data<AppState>,
    auth:  AuthenticatedUser,
    path:  web::Path<Uuid>,
) -> HttpResponse {
    match state.orders.cancel(path.into_inner(), auth.id(), auth.is_admin()).await {
        Ok(resp) => ok(resp),
        Err(e)   => error_response(e),
    }
}

/// POST /api/v1/orders/{id}/fulfil  (admin / vendor)
pub async fn fulfil_order(
    state: web::Data<AppState>,
    auth:  AuthenticatedUser,
    path:  web::Path<Uuid>,
) -> HttpResponse {
    if !auth.is_admin() && !auth.is_vendor() {
        return HttpResponse::Forbidden().json(serde_json::json!({"error": "Forbidden"}));
    }
    match state.orders.mark_fulfilled(path.into_inner(), auth.id()).await {
        Ok(resp) => ok(resp),
        Err(e)   => error_response(e),
    }
}
