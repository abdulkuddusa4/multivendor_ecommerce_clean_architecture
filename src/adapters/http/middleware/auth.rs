use actix_web::{
    dev::Payload, error::ErrorUnauthorized, web, FromRequest, HttpRequest,
};
use futures::future::{ready, Ready};
use std::sync::Arc;

use crate::{
    application::services::token_service::{verify_token, Claims},
    infrastructure::config::AppConfig,
};

/// Inject this into any handler that requires authentication.
/// It validates the Bearer token and exposes the JWT claims.
#[derive(Debug, Clone)]
pub struct AuthenticatedUser(pub Claims);

impl AuthenticatedUser {
    pub fn id(&self)       -> uuid::Uuid { self.0.user_id().expect("valid uuid in token") }
    pub fn is_admin(&self)  -> bool       { self.0.is_admin() }
    pub fn is_vendor(&self) -> bool       { self.0.is_vendor() }
}

impl FromRequest for AuthenticatedUser {
    type Error  = actix_web::Error;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        let config = req
            .app_data::<web::Data<Arc<AppConfig>>>()
            .map(|d| d.as_ref().clone());

        let Some(config) = config else {
            return ready(Err(ErrorUnauthorized("Server misconfiguration")));
        };

        let token = req
            .headers()
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .map(str::to_owned);

        match token {
            None => ready(Err(ErrorUnauthorized("Missing Authorization header"))),
            Some(t) => match verify_token(&t, &config) {
                Ok(claims) => ready(Ok(AuthenticatedUser(claims))),
                Err(e)     => ready(Err(ErrorUnauthorized(e.to_string()))),
            },
        }
    }
}

/// Optional auth — succeeds with None when no token is present.
pub struct OptionalUser(pub Option<AuthenticatedUser>);

impl FromRequest for OptionalUser {
    type Error  = actix_web::Error;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, payload: &mut Payload) -> Self::Future {
        match AuthenticatedUser::from_request(req, payload).into_inner() {
            Ok(u)  => ready(Ok(OptionalUser(Some(u)))),
            Err(_) => ready(Ok(OptionalUser(None))),
        }
    }
}
