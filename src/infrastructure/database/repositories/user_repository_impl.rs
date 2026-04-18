use async_trait::async_trait;
use sea_orm::{ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};
use uuid::Uuid;

use crate::{
    domain::{
        entities::user::{User, UserRole},
        errors::DomainError,
        repositories::UserRepository,
    },
    infrastructure::database::models::user_model::{self, Entity as UserEntity},
};

pub struct UserRepositoryImpl {
    db: DatabaseConnection,
}

impl UserRepositoryImpl {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

fn model_to_domain(m: user_model::Model) -> Result<User, DomainError> {
    Ok(User {
        id:            m.id,
        email:         m.email,
        password_hash: m.password_hash,
        full_name:     m.full_name,
        role:          UserRole::try_from(m.role).map_err(DomainError::Validation)?,
        is_active:     m.is_active,
        created_at:    m.created_at,
        updated_at:    m.updated_at,
    })
}

fn domain_to_active(u: &User) -> user_model::ActiveModel {
    user_model::ActiveModel {
        id:            Set(u.id),
        email:         Set(u.email.clone()),
        password_hash: Set(u.password_hash.clone()),
        full_name:     Set(u.full_name.clone()),
        role:          Set(u.role.to_string()),
        is_active:     Set(u.is_active),
        created_at:    Set(u.created_at.into()),
        updated_at:    Set(u.updated_at.into()),
    }
}

#[async_trait]
impl UserRepository for UserRepositoryImpl {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, DomainError> {
        let model = UserEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        model.map(model_to_domain).transpose()
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>, DomainError> {
        let model = UserEntity::find()
            .filter(user_model::Column::Email.eq(email))
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        model.map(model_to_domain).transpose()
    }

    async fn save(&self, user: &User) -> Result<User, DomainError> {
        let active = domain_to_active(user);
        let model  = active
            .insert(&self.db)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        model_to_domain(model)
    }

    async fn update(&self, user: &User) -> Result<User, DomainError> {
        let active = domain_to_active(user);
        let model  = active
            .update(&self.db)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        model_to_domain(model)
    }

    async fn delete(&self, id: Uuid) -> Result<(), DomainError> {
        UserEntity::delete_by_id(id)
            .exec(&self.db)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        Ok(())
    }
}
