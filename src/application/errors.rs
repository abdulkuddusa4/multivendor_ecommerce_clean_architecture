use thiserror::Error;

use crate::domain::errors::DomainError;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Conflict: {0}")]
    Conflict(String),

    #[error("Unauthorised: {0}")]
    Unauthorised(String),

    #[error("Forbidden: {0}")]
    Forbidden(String),

    #[error("Payment error: {0}")]
    Payment(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl From<DomainError> for AppError {
    fn from(e: DomainError) -> Self {
        match e {
            DomainError::NotFound(m)          => AppError::NotFound(m),
            DomainError::Validation(m)        => AppError::Validation(m),
            DomainError::Conflict(m)          => AppError::Conflict(m),
            DomainError::InsufficientStock(m) => AppError::Validation(m),
            DomainError::Unauthorised(m)      => AppError::Unauthorised(m),
            DomainError::Repository(m)        => AppError::Internal(m),
            DomainError::Unexpected(m)        => AppError::Internal(m),
        }
    }
}
