use actix_web::{web, HttpResponse};
use uuid::Uuid;
use validator::Validate;

use crate::{
    adapters::http::{created, error_response, ok, AppState},
    adapters::http::middleware::auth::AuthenticatedUser,
    application::dtos::{CreateProductDto, PaginationParams, UpdateProductDto},
};

}

/// GET /api/v1/products
pub async fn list_products(
    state:  web::Data<AppState>,
    params: web::Query<PaginationParams>,
) -> HttpResponse {
    match state.products.list(params.page(), params.per_page()).await {
        Ok(resp) => ok(resp),
        Err(e)   => error_response(e),
    }
}

/// GET /api/v1/vendors/{vendor_id}/products
pub async fn list_vendor_products(
    state:  web::Data<AppState>,
    path:   web::Path<Uuid>,
    params: web::Query<PaginationParams>,
) -> HttpResponse {
    match state.products.list_by_vendor(path.into_inner(), params.page(), params.per_page()).await {
        Ok(resp) => ok(resp),
        Err(e)   => error_response(e),
    }
}

/// GET /api/v1/products/{id}
pub async fn get_product(
    state: web::Data<AppState>,
    path:  web::Path<Uuid>,
) -> HttpResponse {
    match state.products.get(path.into_inner()).await {
        Ok(resp) => ok(resp),
        Err(e)   => error_response(e),
    }
}

/// POST /api/v1/vendors/{vendor_id}/products
pub async fn create_product(
    state: web::Data<AppState>,
    auth:  AuthenticatedUser,
    path:  web::Path<Uuid>,
    body:  web::Json<CreateProductDto>,
) -> HttpResponse {
    if let Err(e) = body.validate() {
        return HttpResponse::BadRequest().json(e);
    }
    match state.products.create(path.into_inner(), auth.id(), body.into_inner()).await {
        Ok(resp) => created(resp),
        Err(e)   => error_response(e),
    }
}

/// PATCH /api/v1/products/{id}
pub async fn update_product(
    state: web::Data<AppState>,
    auth:  AuthenticatedUser,
    path:  web::Path<Uuid>,
    body:  web::Json<UpdateProductDto>,
) -> HttpResponse {
    if let Err(e) = body.validate() {
        return HttpResponse::BadRequest().json(e);
    }
    match state.products.update(path.into_inner(), auth.id(), body.into_inner()).await {
        Ok(resp) => ok(resp),
        Err(e)   => error_response(e),
    }
}

/// DELETE /api/v1/products/{id}
pub async fn delete_product(
    state: web::Data<AppState>,
    auth:  AuthenticatedUser,
    path:  web::Path<Uuid>,
) -> HttpResponse {
    match state.products.delete(path.into_inner(), auth.id()).await {
        Ok(())  => HttpResponse::NoContent().finish(),
        Err(e)  => error_response(e),
    }
}
