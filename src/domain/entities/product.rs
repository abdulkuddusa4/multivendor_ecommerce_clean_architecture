use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ProductStatus {
    Active,
    Inactive,
    OutOfStock,
}

impl std::fmt::Display for ProductStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProductStatus::Active     => write!(f, "active"),
            ProductStatus::Inactive   => write!(f, "inactive"),
            ProductStatus::OutOfStock => write!(f, "out_of_stock"),
        }
    }
}

impl TryFrom<String> for ProductStatus {
    type Error = String;
    fn try_from(s: String) -> Result<Self, Self::Error> {
        match s.as_str() {
            "active"       => Ok(ProductStatus::Active),
            "inactive"     => Ok(ProductStatus::Inactive),
            "out_of_stock" => Ok(ProductStatus::OutOfStock),
            other          => Err(format!("Unknown product status: {other}")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {
    pub id:          Uuid,
    pub vendor_id:   Uuid,
    pub name:        String,
    pub description: String,
    pub price:       Decimal,
    pub stock:       i32,
    pub status:      ProductStatus,
    pub created_at:  DateTime<Utc>,
    pub updated_at:  DateTime<Utc>,
}

impl Product {
    pub fn new(
        id:          Uuid,
        vendor_id:   Uuid,
        name:        String,
        description: String,
        price:       Decimal,
        stock:       i32,
    ) -> Self {
        let now = Utc::now();
        let status = if stock > 0 { ProductStatus::Active } else { ProductStatus::OutOfStock };
        Self { id, vendor_id, name, description, price, stock, status, created_at: now, updated_at: now }
    }

    pub fn is_available(&self) -> bool {
        self.status == ProductStatus::Active && self.stock > 0
    }

    pub fn reduce_stock(&mut self, quantity: i32) -> Result<(), String> {
        if self.stock < quantity {
            return Err(format!("Insufficient stock: have {}, need {}", self.stock, quantity));
        }
        self.stock -= quantity;
        if self.stock == 0 { self.status = ProductStatus::OutOfStock; }
        Ok(())
    }
}
