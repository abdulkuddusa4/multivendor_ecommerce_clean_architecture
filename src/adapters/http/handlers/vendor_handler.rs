use actix_web::{web, HttpResponse};
use uuid::Uuid;
use validator::Validate;

use crate::{
    adapters::http::{created, error_response, ok, AppState},
    adapters::http::middleware::auth::AuthenticatedUser,
    application::{
        dtos::{CreateVendorDto, PaginationParams, UpdateVendorDto},
        errors::AppError,
    },
};

/// POST /api/v1/vendors
pub async fn create_vendor(
    state: web::Data<AppState>,
    auth:  AuthenticatedUser,
    body:  web::Json<CreateVendorDto>,
) -> HttpResponse {
    if let Err(e) = body.validate() {
        return HttpResponse::BadRequest().json(e);
    }
    match state.vendors.create(auth.id(), body.into_inner()).await {
        Ok(resp) => created(resp),
        Err(e)   => error_response(e),
    }
}

/// GET /api/v1/vendors
pub async fn list_vendors(
    state:  web::Data<AppState>,
    params: web::Query<PaginationParams>,
) -> HttpResponse {
    match state.vendors.list(params.page(), params.per_page()).await {
        Ok(resp) => ok(resp),
        Err(e)   => error_response(e),
    }
}

/// GET /api/v1/vendors/{id}
pub async fn get_vendor(
    state: web::Data<AppState>,
    path:  web::Path<Uuid>,
) -> HttpResponse {
    match state.vendors.get(path.into_inner()).await {
        Ok(resp) => ok(resp),
        Err(e)   => error_response(e),
    }
}

/// PATCH /api/v1/vendors/{id}
pub async fn update_vendor(
    state: web::Data<AppState>,
    auth:  AuthenticatedUser,
    path:  web::Path<Uuid>,
    body:  web::Json<UpdateVendorDto>,
) -> HttpResponse {
    if let Err(e) = body.validate() {
        return HttpResponse::BadRequest().json(e);
    }
    match state.vendors.update(path.into_inner(), auth.id(), body.into_inner()).await {
        Ok(resp) => ok(resp),
        Err(e)   => error_response(e),
    }
}

/// POST /api/v1/vendors/{id}/approve  (admin only)
pub async fn approve_vendor(
    state: web::Data<AppState>,
    auth:  AuthenticatedUser,
    path:  web::Path<Uuid>,
) -> HttpResponse {
    if !auth.is_admin() {
        return error_response(AppError::Forbidden("Admin access required".to_string()));
    }
    match state.vendors.approve(path.into_inner(), auth.id()).await {
        Ok(resp) => ok(resp),
        Err(e)   => error_response(e),
    }
}

/// POST /api/v1/vendors/{id}/suspend  (admin only)
pub async fn suspend_vendor(
    state: web::Data<AppState>,
    auth:  AuthenticatedUser,
    path:  web::Path<Uuid>,
) -> HttpResponse {
    if !auth.is_admin() {
        return error_response(AppError::Forbidden("Admin access required".to_string()));
    }
    match state.vendors.suspend(path.into_inner(), auth.id()).await {
        Ok(resp) => ok(resp),
        Err(e)   => error_response(e),
    }
}
