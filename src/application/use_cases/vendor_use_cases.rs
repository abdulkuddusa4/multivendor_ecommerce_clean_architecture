use std::sync::Arc;
use uuid::Uuid;

use crate::{
    application::{
        dtos::{CreateVendorDto, UpdateVendorDto, VendorResponse},
        errors::AppError,
    },
    domain::{
        entities::{user::UserRole, vendor::{Vendor, VendorStatus}},
        repositories::{UserRepository, VendorRepository},
    },
};

pub struct VendorUseCases {
    pub vendor_repo: Arc<dyn VendorRepository>,
    pub user_repo:   Arc<dyn UserRepository>,
}

impl VendorUseCases {
    pub fn new(vendor_repo: Arc<dyn VendorRepository>, user_repo: Arc<dyn UserRepository>) -> Self {
        Self { vendor_repo, user_repo }
    }

    pub async fn create(&self, owner_id: Uuid, dto: CreateVendorDto) -> Result<VendorResponse, AppError> {
        // Ensure the user exists and has the right role
        let mut owner = self
            .user_repo
            .find_by_id(owner_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("User {owner_id} not found")))?;

        // Upgrade role to VendorOwner if they aren't already
        if owner.role == UserRole::Customer {
            owner.role      = UserRole::VendorOwner;
            owner.updated_at = chrono::Utc::now();
            self.user_repo.update(&owner).await?;
        }

        let vendor = Vendor::new(Uuid::new_v4(), owner_id, dto.name, dto.description);
        let saved  = self.vendor_repo.save(&vendor).await?;
        Ok(to_response(saved))
    }

    pub async fn get(&self, id: Uuid) -> Result<VendorResponse, AppError> {
        let v = self
            .vendor_repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Vendor {id} not found")))?;
        Ok(to_response(v))
    }

    pub async fn list(&self, page: u64, per_page: u64) -> Result<Vec<VendorResponse>, AppError> {
        let vendors = self.vendor_repo.list(page, per_page).await?;
        Ok(vendors.into_iter().map(to_response).collect())
    }

    pub async fn update(
        &self,
        id:       Uuid,
        owner_id: Uuid,
        dto:      UpdateVendorDto,
    ) -> Result<VendorResponse, AppError> {
        let mut vendor = self
            .vendor_repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Vendor {id} not found")))?;

        if vendor.owner_id != owner_id {
            return Err(AppError::Forbidden("You do not own this vendor".to_string()));
        }

        if let Some(name)        = dto.name        { vendor.name        = name;        }
        if let Some(description) = dto.description { vendor.description = description; }
        vendor.updated_at = chrono::Utc::now();

        let updated = self.vendor_repo.update(&vendor).await?;
        Ok(to_response(updated))
    }

    pub async fn approve(&self, id: Uuid, admin_id: Uuid) -> Result<VendorResponse, AppError> {
        let user = self
            .user_repo
            .find_by_id(admin_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Admin not found".to_string()))?;

        if !user.is_admin() {
            return Err(AppError::Forbidden("Admin access required".to_string()));
        }

        let mut vendor = self
            .vendor_repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Vendor {id} not found")))?;

        vendor.status     = VendorStatus::Active;
        vendor.updated_at = chrono::Utc::now();
        let updated = self.vendor_repo.update(&vendor).await?;
        Ok(to_response(updated))
    }

    pub async fn suspend(&self, id: Uuid, admin_id: Uuid) -> Result<VendorResponse, AppError> {
        let user = self
            .user_repo
            .find_by_id(admin_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Admin not found".to_string()))?;

        if !user.is_admin() {
            return Err(AppError::Forbidden("Admin access required".to_string()));
        }

        let mut vendor = self
            .vendor_repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Vendor {id} not found")))?;

        vendor.status     = VendorStatus::Suspended;
        vendor.updated_at = chrono::Utc::now();
        let updated = self.vendor_repo.update(&vendor).await?;
        Ok(to_response(updated))
    }
}

fn to_response(v: Vendor) -> VendorResponse {
    VendorResponse {
        id:          v.id,
        owner_id:    v.owner_id,
        name:        v.name,
        description: v.description,
        status:      v.status.to_string(),
    }
}
