use async_trait::async_trait;
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait,
    PaginatorTrait, QueryFilter, QueryOrder,
};
use uuid::Uuid;

use crate::{
    domain::{
        entities::product::{Product, ProductStatus},
        errors::DomainError,
        repositories::ProductRepository,
    },
    infrastructure::database::models::product_model::{self, Entity as ProductEntity},
};

pub struct ProductRepositoryImpl {
    db: DatabaseConnection,
}

impl ProductRepositoryImpl {
    pub fn new(db: DatabaseConnection) -> Self { Self { db } }
}

fn model_to_domain(m: product_model::Model) -> Result<Product, DomainError> {
    Ok(Product {
        id:          m.id,
        vendor_id:   m.vendor_id,
        name:        m.name,
        description: m.description,
        price:       m.price,
        stock:       m.stock,
        status:      ProductStatus::try_from(m.status).map_err(DomainError::Validation)?,
        created_at:  m.created_at,
        updated_at:  m.updated_at,
    })
}

fn domain_to_active(p: &Product) -> product_model::ActiveModel {
    product_model::ActiveModel {
        id:          Set(p.id),
        vendor_id:   Set(p.vendor_id),
        name:        Set(p.name.clone()),
        description: Set(p.description.clone()),
        price:       Set(p.price),
        stock:       Set(p.stock),
        status:      Set(p.status.to_string()),
        created_at:  Set(p.created_at.into()),
        updated_at:  Set(p.updated_at.into()),
    }
}

#[async_trait]
impl ProductRepository for ProductRepositoryImpl {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Product>, DomainError> {
        let m = ProductEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        m.map(model_to_domain).transpose()
    }

    async fn find_by_vendor_id(
        &self,
        vendor_id: Uuid,
        page:      u64,
        per_page:  u64,
    ) -> Result<Vec<Product>, DomainError> {
        ProductEntity::find()
            .filter(product_model::Column::VendorId.eq(vendor_id))
            .order_by_desc(product_model::Column::CreatedAt)
            .paginate(&self.db, per_page)
            .fetch_page(page - 1)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?
            .into_iter()
            .map(model_to_domain)
            .collect()
    }

    async fn list(&self, page: u64, per_page: u64) -> Result<Vec<Product>, DomainError> {
        ProductEntity::find()
            .filter(product_model::Column::Status.eq("active"))
            .order_by_desc(product_model::Column::CreatedAt)
            .paginate(&self.db, per_page)
            .fetch_page(page - 1)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?
            .into_iter()
            .map(model_to_domain)
            .collect()
    }

    async fn save(&self, product: &Product) -> Result<Product, DomainError> {
        let m = domain_to_active(product)
            .insert(&self.db)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        model_to_domain(m)
    }

    async fn update(&self, product: &Product) -> Result<Product, DomainError> {
        let m = domain_to_active(product)
            .update(&self.db)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        model_to_domain(m)
    }

    async fn delete(&self, id: Uuid) -> Result<(), DomainError> {
        ProductEntity::delete_by_id(id)
            .exec(&self.db)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        Ok(())
    }
}
