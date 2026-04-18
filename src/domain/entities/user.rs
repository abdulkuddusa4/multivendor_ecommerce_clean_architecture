use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum UserRole {
    Customer,
    VendorOwner,
    Admin,
}

impl std::fmt::Display for UserRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UserRole::Customer    => write!(f, "customer"),
            UserRole::VendorOwner => write!(f, "vendor_owner"),
            UserRole::Admin       => write!(f, "admin"),
        }
    }
}

impl TryFrom<String> for UserRole {
    type Error = String;
    fn try_from(s: String) -> Result<Self, Self::Error> {
        match s.as_str() {
            "customer"     => Ok(UserRole::Customer),
            "vendor_owner" => Ok(UserRole::VendorOwner),
            "admin"        => Ok(UserRole::Admin),
            other          => Err(format!("Unknown role: {other}")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id:            Uuid,
    pub email:         String,
    pub password_hash: String,
    pub full_name:     String,
    pub role:          UserRole,
    pub is_active:     bool,
    pub created_at:    DateTime<Utc>,
    pub updated_at:    DateTime<Utc>,
}

impl User {
    pub fn new(
        id:            Uuid,
        email:         String,
        password_hash: String,
        full_name:     String,
        role:          UserRole,
    ) -> Self {
        let now = Utc::now();
        Self { id, email, password_hash, full_name, role, is_active: true, created_at: now, updated_at: now }
    }

    pub fn is_admin(&self)  -> bool { self.role == UserRole::Admin }
    pub fn is_vendor(&self) -> bool { self.role == UserRole::VendorOwner }
}
