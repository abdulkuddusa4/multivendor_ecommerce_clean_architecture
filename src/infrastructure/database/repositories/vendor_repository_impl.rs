use async_trait::async_trait;
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait,
    PaginatorTrait, QueryFilter, QueryOrder,
};
use uuid::Uuid;

use crate::{
    domain::{
        entities::vendor::{Vendor, VendorStatus},
        errors::DomainError,
        repositories::VendorRepository,
    },
    infrastructure::database::models::vendor_model::{self, Entity as VendorEntity},
};

pub struct VendorRepositoryImpl {
    db: DatabaseConnection,
}

impl VendorRepositoryImpl {
    pub fn new(db: DatabaseConnection) -> Self { Self { db } }
}

fn model_to_domain(m: vendor_model::Model) -> Result<Vendor, DomainError> {
    Ok(Vendor {
        id:          m.id,
        owner_id:    m.owner_id,
        name:        m.name,
        description: m.description,
        status:      VendorStatus::try_from(m.status).map_err(DomainError::Validation)?,
        created_at:  m.created_at,
        updated_at:  m.updated_at,
    })
}

fn domain_to_active(v: &Vendor) -> vendor_model::ActiveModel {
    vendor_model::ActiveModel {
        id:          Set(v.id),
        owner_id:    Set(v.owner_id),
        name:        Set(v.name.clone()),
        description: Set(v.description.clone()),
        status:      Set(v.status.to_string()),
        created_at:  Set(v.created_at.into()),
        updated_at:  Set(v.updated_at.into()),
    }
}

#[async_trait]
impl VendorRepository for VendorRepositoryImpl {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Vendor>, DomainError> {
        let m = VendorEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        m.map(model_to_domain).transpose()
    }

    async fn find_by_owner_id(&self, owner_id: Uuid) -> Result<Vec<Vendor>, DomainError> {
        VendorEntity::find()
            .filter(vendor_model::Column::OwnerId.eq(owner_id))
            .all(&self.db)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?
            .into_iter()
            .map(model_to_domain)
            .collect()
    }

    async fn list(&self, page: u64, per_page: u64) -> Result<Vec<Vendor>, DomainError> {
        VendorEntity::find()
            .order_by_desc(vendor_model::Column::CreatedAt)
            .paginate(&self.db, per_page)
            .fetch_page(page - 1)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?
            .into_iter()
            .map(model_to_domain)
            .collect()
    }

    async fn save(&self, vendor: &Vendor) -> Result<Vendor, DomainError> {
        let m = domain_to_active(vendor)
            .insert(&self.db)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        model_to_domain(m)
    }

    async fn update(&self, vendor: &Vendor) -> Result<Vendor, DomainError> {
        let m = domain_to_active(vendor)
            .update(&self.db)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        model_to_domain(m)
    }

    async fn delete(&self, id: Uuid) -> Result<(), DomainError> {
        VendorEntity::delete_by_id(id)
            .exec(&self.db)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        Ok(())
    }
}
