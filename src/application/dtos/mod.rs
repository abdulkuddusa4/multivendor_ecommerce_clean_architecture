use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

// Auth / User

#[derive(Debug, Deserialize, Validate)]
pub struct RegisterUserDto {
    #[validate(email(message = "Invalid email address"))]
    pub email:     String,
    #[validate(length(min = 8, message = "Password must be at least 8 characters"))]
    pub password:  String,
    #[validate(length(min = 2, message = "Full name must be at least 2 characters"))]
    pub full_name: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct LoginDto {
    #[validate(email)]
    pub email:    String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub access_token: String,
    pub token_type:   String,
    pub user:         UserResponse,
}

#[derive(Debug, Serialize, Clone)]
pub struct UserResponse {
    pub id:         Uuid,
    pub email:      String,
    pub full_name:  String,
    pub role:       String,
    pub is_active:  bool,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateUserDto {
    #[validate(length(min = 2))]
    pub full_name: Option<String>,
    #[validate(length(min = 8))]
    pub password:  Option<String>,
}

// Vendor

#[derive(Debug, Deserialize, Validate)]
pub struct CreateVendorDto {
    #[validate(length(min = 2, message = "Vendor name must be at least 2 characters"))]
    pub name:        String,
    #[validate(length(min = 10, message = "Description must be at least 10 characters"))]
    pub description: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateVendorDto {
    #[validate(length(min = 2))]
    pub name:        Option<String>,
    #[validate(length(min = 10))]
    pub description: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct VendorResponse {
    pub id:          Uuid,
    pub owner_id:    Uuid,
    pub name:        String,
    pub description: String,
    pub status:      String,
}

// Product

#[derive(Debug, Deserialize, Validate)]
pub struct CreateProductDto {
    #[validate(length(min = 2))]
    pub name:        String,
    #[validate(length(min = 5))]
    pub description: String,
    pub price:       Decimal,
    #[validate(range(min = 0))]
    pub stock:       i32,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateProductDto {
    #[validate(length(min = 2))]
    pub name:        Option<String>,
    #[validate(length(min = 5))]
    pub description: Option<String>,
    pub price:       Option<Decimal>,
    pub stock:       Option<i32>,
    pub status:      Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ProductResponse {
    pub id:          Uuid,
    pub vendor_id:   Uuid,
    pub name:        String,
    pub description: String,
    pub price:       Decimal,
    pub stock:       i32,
    pub status:      String,
}

#[derive(Debug, Deserialize)]
pub struct PaginationParams {
    pub page:     Option<u64>,
    pub per_page: Option<u64>,
}

impl PaginationParams {
    pub fn page(&self)     -> u64 { self.page.unwrap_or(1).max(1) }
    pub fn per_page(&self) -> u64 { self.per_page.unwrap_or(20).clamp(1, 100) }
}

// Order

#[derive(Debug, Deserialize, Validate)]
pub struct CreateOrderDto {
    pub items:            Vec<OrderItemDto>,
    #[validate(length(min = 5))]
    pub shipping_address: String,
    pub currency:         Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct OrderItemDto {
    pub product_id: Uuid,
    pub quantity:   i32,
}

#[derive(Debug, Serialize)]
pub struct OrderResponse {
    pub id:                       Uuid,
    pub customer_id:              Uuid,
    pub items:                    Vec<OrderItemResponse>,
    pub status:                   String,
    pub total_amount:             Decimal,
    pub stripe_payment_intent_id: Option<String>,
    pub shipping_address:         String,
}

#[derive(Debug, Serialize)]
pub struct OrderItemResponse {
    pub id:         Uuid,
    pub product_id: Uuid,
    pub vendor_id:  Uuid,
    pub quantity:   i32,
    pub unit_price: Decimal,
    pub subtotal:   Decimal,
}

// Payment

#[derive(Debug, Serialize)]
pub struct PaymentResponse {
    pub id:                       Uuid,
    pub order_id:                 Uuid,
    pub stripe_payment_intent_id: String,
    pub client_secret:            Option<String>,
    pub amount:                   Decimal,
    pub currency:                 String,
    pub status:                   String,
}
