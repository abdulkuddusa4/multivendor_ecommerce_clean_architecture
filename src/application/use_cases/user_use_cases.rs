use std::sync::Arc;
use uuid::Uuid;

use crate::{
    application::{
        dtos::{AuthResponse, LoginDto, RegisterUserDto, UpdateUserDto, UserResponse},
        errors::AppError,
    },
    domain::{
        entities::user::{User, UserRole},
        repositories::UserRepository,
    },
    infrastructure::config::AppConfig,
};

pub struct UserUseCases {
    pub repo:   Arc<dyn UserRepository>,
    pub config: Arc<AppConfig>,
}

impl UserUseCases {
    pub fn new(repo: Arc<dyn UserRepository>, config: Arc<AppConfig>) -> Self {
        Self { repo, config }
    }

    pub async fn register(&self, dto: RegisterUserDto) -> Result<AuthResponse, AppError> {
        // Check uniqueness
        if self.repo.find_by_email(&dto.email).await?.is_some() {
            return Err(AppError::Conflict(format!("Email {} is already in use", dto.email)));
        }

        let password_hash = bcrypt::hash(&dto.password, bcrypt::DEFAULT_COST)
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let user = User::new(
            Uuid::new_v4(),
            dto.email,
            password_hash,
            dto.full_name,
            UserRole::Customer,
        );

        let saved = self.repo.save(&user).await?;
        let token = crate::application::services::token_service::create_token(&saved, &self.config)?;

        Ok(AuthResponse {
            access_token: token,
            token_type:   "Bearer".to_string(),
            user:         user_to_response(saved),
        })
    }

    pub async fn login(&self, dto: LoginDto) -> Result<AuthResponse, AppError> {
        let user = self
            .repo
            .find_by_email(&dto.email)
            .await?
            .ok_or_else(|| AppError::Unauthorised("Invalid credentials".to_string()))?;

        let valid = bcrypt::verify(&dto.password, &user.password_hash)
            .map_err(|e| AppError::Internal(e.to_string()))?;

        if !valid {
            return Err(AppError::Unauthorised("Invalid credentials".to_string()));
        }
        if !user.is_active {
            return Err(AppError::Unauthorised("Account is inactive".to_string()));
        }

        let token = crate::application::services::token_service::create_token(&user, &self.config)?;

        Ok(AuthResponse {
            access_token: token,
            token_type:   "Bearer".to_string(),
            user:         user_to_response(user),
        })
    }

    pub async fn get_profile(&self, id: Uuid) -> Result<UserResponse, AppError> {
        let user = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("User {id} not found")))?;
        Ok(user_to_response(user))
    }

    pub async fn update_profile(&self, id: Uuid, dto: UpdateUserDto) -> Result<UserResponse, AppError> {
        let mut user = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("User {id} not found")))?;

        if let Some(name) = dto.full_name {
            user.full_name = name;
        }
        if let Some(password) = dto.password {
            user.password_hash = bcrypt::hash(&password, bcrypt::DEFAULT_COST)
                .map_err(|e| AppError::Internal(e.to_string()))?;
        }
        user.updated_at = chrono::Utc::now();

        let updated = self.repo.update(&user).await?;
        Ok(user_to_response(updated))
    }
}

fn user_to_response(u: User) -> UserResponse {
    UserResponse {
        id:        u.id,
        email:     u.email,
        full_name: u.full_name,
        role:      u.role.to_string(),
        is_active: u.is_active,
    }
}
