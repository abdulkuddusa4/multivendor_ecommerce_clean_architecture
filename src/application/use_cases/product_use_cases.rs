use std::sync::Arc;
use uuid::Uuid;

use crate::{
    application::{
        dtos::{CreateProductDto, ProductResponse, UpdateProductDto},
        errors::AppError,
    },
    domain::{
        entities::product::{Product, ProductStatus},
        repositories::{ProductRepository, VendorRepository},
    },
};

pub struct ProductUseCases {
    pub product_repo: Arc<dyn ProductRepository>,
    pub vendor_repo:  Arc<dyn VendorRepository>,
}

impl ProductUseCases {
    pub fn new(product_repo: Arc<dyn ProductRepository>, vendor_repo: Arc<dyn VendorRepository>) -> Self {
        Self { product_repo, vendor_repo }
    }

    pub async fn create(
        &self,
        vendor_id: Uuid,
        owner_id:  Uuid,
        dto:       CreateProductDto,
    ) -> Result<ProductResponse, AppError> {
        let vendor = self
            .vendor_repo
            .find_by_id(vendor_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Vendor {vendor_id} not found")))?;

        if vendor.owner_id != owner_id {
            return Err(AppError::Forbidden("You do not own this vendor".to_string()));
        }
        if !vendor.is_active() {
            return Err(AppError::Forbidden("Vendor is not active".to_string()));
        }

        let product = Product::new(
            Uuid::new_v4(),
            vendor_id,
            dto.name,
            dto.description,
            dto.price,
            dto.stock,
        );
        let saved = self.product_repo.save(&product).await?;
        Ok(to_response(saved))
    }

    pub async fn get(&self, id: Uuid) -> Result<ProductResponse, AppError> {
        let p = self
            .product_repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Product {id} not found")))?;
        Ok(to_response(p))
    }

    pub async fn list(&self, page: u64, per_page: u64) -> Result<Vec<ProductResponse>, AppError> {
        let products = self.product_repo.list(page, per_page).await?;
        Ok(products.into_iter().map(to_response).collect())
    }

    pub async fn list_by_vendor(
        &self,
        vendor_id: Uuid,
        page:      u64,
        per_page:  u64,
    ) -> Result<Vec<ProductResponse>, AppError> {
        let products = self.product_repo.find_by_vendor_id(vendor_id, page, per_page).await?;
        Ok(products.into_iter().map(to_response).collect())
    }

    pub async fn update(
        &self,
        id:       Uuid,
        owner_id: Uuid,
        dto:      UpdateProductDto,
    ) -> Result<ProductResponse, AppError> {
        let mut product = self
            .product_repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Product {id} not found")))?;

        // Verify ownership through vendor
        let vendor = self
            .vendor_repo
            .find_by_id(product.vendor_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Vendor not found".to_string()))?;

        if vendor.owner_id != owner_id {
            return Err(AppError::Forbidden("You do not own this product".to_string()));
        }

        if let Some(name)        = dto.name        { product.name        = name; }
        if let Some(description) = dto.description { product.description = description; }
        if let Some(price)       = dto.price       { product.price       = price; }
        if let Some(stock)       = dto.stock       {
            product.stock = stock;
            if stock == 0 { product.status = ProductStatus::OutOfStock; }
        }
        if let Some(status_str) = dto.status {
            product.status = ProductStatus::try_from(status_str)
                .map_err(|e| AppError::Validation(e))?;
        }
        product.updated_at = chrono::Utc::now();

        let updated = self.product_repo.update(&product).await?;
        Ok(to_response(updated))
    }

    pub async fn delete(&self, id: Uuid, owner_id: Uuid) -> Result<(), AppError> {
        let product = self
            .product_repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Product {id} not found")))?;

        let vendor = self
            .vendor_repo
            .find_by_id(product.vendor_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Vendor not found".to_string()))?;

        if vendor.owner_id != owner_id {
            return Err(AppError::Forbidden("You do not own this product".to_string()));
        }

        self.product_repo.delete(id).await?;
        Ok(())
    }
}

fn to_response(p: Product) -> ProductResponse {
    ProductResponse {
        id:          p.id,
        vendor_id:   p.vendor_id,
        name:        p.name,
        description: p.description,
        price:       p.price,
        stock:       p.stock,
        status:      p.status.to_string(),
    }
}
