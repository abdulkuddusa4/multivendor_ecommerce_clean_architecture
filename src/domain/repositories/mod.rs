use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::{
    entities::{
        order::{Order, OrderItem},
        payment::Payment,
        product::Product,
        user::User,
        vendor::Vendor,
    },
    errors::DomainError,
};


#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, DomainError>;
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, DomainError>;
    async fn save(&self, user: &User) -> Result<User, DomainError>;
    async fn update(&self, user: &User) -> Result<User, DomainError>;
    async fn delete(&self, id: Uuid) -> Result<(), DomainError>;
}


#[async_trait]
pub trait VendorRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Vendor>, DomainError>;
    async fn find_by_owner_id(&self, owner_id: Uuid) -> Result<Vec<Vendor>, DomainError>;
    async fn list(&self, page: u64, per_page: u64) -> Result<Vec<Vendor>, DomainError>;
    async fn save(&self, vendor: &Vendor) -> Result<Vendor, DomainError>;
    async fn update(&self, vendor: &Vendor) -> Result<Vendor, DomainError>;
    async fn delete(&self, id: Uuid) -> Result<(), DomainError>;
}


#[async_trait]
pub trait ProductRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Product>, DomainError>;
    async fn find_by_vendor_id(&self, vendor_id: Uuid, page: u64, per_page: u64) -> Result<Vec<Product>, DomainError>;
    async fn list(&self, page: u64, per_page: u64) -> Result<Vec<Product>, DomainError>;
    async fn save(&self, product: &Product) -> Result<Product, DomainError>;
    async fn update(&self, product: &Product) -> Result<Product, DomainError>;
    async fn delete(&self, id: Uuid) -> Result<(), DomainError>;
}


#[async_trait]
pub trait OrderRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Order>, DomainError>;
    async fn find_by_customer_id(&self, customer_id: Uuid, page: u64, per_page: u64) -> Result<Vec<Order>, DomainError>;
    async fn find_items_by_order_id(&self, order_id: Uuid) -> Result<Vec<OrderItem>, DomainError>;
    async fn save(&self, order: &Order) -> Result<Order, DomainError>;
    async fn update(&self, order: &Order) -> Result<Order, DomainError>;
}


#[async_trait]
pub trait PaymentRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Payment>, DomainError>;
    async fn find_by_order_id(&self, order_id: Uuid) -> Result<Option<Payment>, DomainError>;
    async fn find_by_stripe_intent_id(&self, intent_id: &str) -> Result<Option<Payment>, DomainError>;
    async fn save(&self, payment: &Payment) -> Result<Payment, DomainError>;
    async fn update(&self, payment: &Payment) -> Result<Payment, DomainError>;
}
