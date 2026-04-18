use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{application::errors::AppError, domain::entities::user::User, infrastructure::config::AppConfig};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub:  String, // user UUID
    pub role: String,
    pub exp:  usize,
    pub iat:  usize,
}

impl Claims {
    pub fn user_id(&self) -> Result<Uuid, AppError> {
        Uuid::parse_str(&self.sub)
            .map_err(|_| AppError::Unauthorised("Invalid token subject".to_string()))
    }

    pub fn is_admin(&self)  -> bool { self.role == "admin" }
    pub fn is_vendor(&self) -> bool { self.role == "vendor_owner" }
}

pub fn create_token(user: &User, config: &AppConfig) -> Result<String, AppError> {
    let now    = Utc::now();
    let expiry = now + Duration::hours(config.jwt_expiry_hours as i64);

    let claims = Claims {
        sub:  user.id.to_string(),
        role: user.role.to_string(),
        exp:  expiry.timestamp() as usize,
        iat:  now.timestamp() as usize,
    };

    encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(config.jwt_secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("Token creation failed: {e}")))
}

pub fn verify_token(token: &str, config: &AppConfig) -> Result<Claims, AppError> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = true;

    decode::<Claims>(
        token,
        &DecodingKey::from_secret(config.jwt_secret.as_bytes()),
        &validation,
    )
    .map(|td| td.claims)
    .map_err(|e| AppError::Unauthorised(format!("Invalid token: {e}")))
}
