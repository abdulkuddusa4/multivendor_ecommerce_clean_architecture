use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum VendorStatus {
    Pending,
    Active,
    Suspended,
}

impl std::fmt::Display for VendorStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VendorStatus::Pending   => write!(f, "pending"),
            VendorStatus::Active    => write!(f, "active"),
            VendorStatus::Suspended => write!(f, "suspended"),
        }
    }
}

impl TryFrom<String> for VendorStatus {
    type Error = String;
    fn try_from(s: String) -> Result<Self, Self::Error> {
        match s.as_str() {
            "pending"   => Ok(VendorStatus::Pending),
            "active"    => Ok(VendorStatus::Active),
            "suspended" => Ok(VendorStatus::Suspended),
            other       => Err(format!("Unknown vendor status: {other}")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vendor {
    pub id:          Uuid,
    pub owner_id:    Uuid,
    pub name:        String,
    pub description: String,
    pub status:      VendorStatus,
    pub created_at:  DateTime<Utc>,
    pub updated_at:  DateTime<Utc>,
}

impl Vendor {
    pub fn new(id: Uuid, owner_id: Uuid, name: String, description: String) -> Self {
        let now = Utc::now();
        Self { id, owner_id, name, description, status: VendorStatus::Pending, created_at: now, updated_at: now }
    }

    pub fn is_active(&self) -> bool { self.status == VendorStatus::Active }
}
