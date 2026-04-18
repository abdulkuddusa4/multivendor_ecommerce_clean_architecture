use actix_web::{web, HttpResponse};
use validator::Validate;

use crate::{
    adapters::http::{created, error_response, ok, AppState},
    adapters::http::middleware::auth::AuthenticatedUser,
    application::dtos::{LoginDto, RegisterUserDto, UpdateUserDto},
};

/// POST /api/v1/auth/register
pub async fn register(
    state: web::Data<AppState>,
    body:  web::Json<RegisterUserDto>,
) -> HttpResponse {
    if let Err(e) = body.validate() {
        return HttpResponse::BadRequest().json(e);
    }
    match state.users.register(body.into_inner()).await {
        Ok(resp) => created(resp),
        Err(e)   => error_response(e),
    }
}

/// POST /api/v1/auth/login
pub async fn login(
    state: web::Data<AppState>,
    body:  web::Json<LoginDto>,
) -> HttpResponse {
    if let Err(e) = body.validate() {
        return HttpResponse::BadRequest().json(e);
    }
    match state.users.login(body.into_inner()).await {
        Ok(resp) => ok(resp),
        Err(e)   => error_response(e),
    }
}

/// GET /api/v1/users/me
pub async fn get_profile(
    state: web::Data<AppState>,
    auth:  AuthenticatedUser,
) -> HttpResponse {
    match state.users.get_profile(auth.id()).await {
        Ok(resp) => ok(resp),
        Err(e)   => error_response(e),
    }
}

/// PATCH /api/v1/users/me
pub async fn update_profile(
    state: web::Data<AppState>,
    auth:  AuthenticatedUser,
    body:  web::Json<UpdateUserDto>,
) -> HttpResponse {
    if let Err(e) = body.validate() {
        return HttpResponse::BadRequest().json(e);
    }
    match state.users.update_profile(auth.id(), body.into_inner()).await {
        Ok(resp) => ok(resp),
        Err(e)   => error_response(e),
    }
}
