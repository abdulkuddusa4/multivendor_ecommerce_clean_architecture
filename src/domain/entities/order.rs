use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum OrderStatus {
    Pending,
    PaymentProcessing,
    Paid,
    Fulfilled,
    Cancelled,
    Refunded,
}

impl std::fmt::Display for OrderStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OrderStatus::Pending           => write!(f, "pending"),
            OrderStatus::PaymentProcessing => write!(f, "payment_processing"),
            OrderStatus::Paid              => write!(f, "paid"),
            OrderStatus::Fulfilled         => write!(f, "fulfilled"),
            OrderStatus::Cancelled         => write!(f, "cancelled"),
            OrderStatus::Refunded          => write!(f, "refunded"),
        }
    }
}

impl TryFrom<String> for OrderStatus {
    type Error = String;
    fn try_from(s: String) -> Result<Self, Self::Error> {
        match s.as_str() {
            "pending"            => Ok(OrderStatus::Pending),
            "payment_processing" => Ok(OrderStatus::PaymentProcessing),
            "paid"               => Ok(OrderStatus::Paid),
            "fulfilled"          => Ok(OrderStatus::Fulfilled),
            "cancelled"          => Ok(OrderStatus::Cancelled),
            "refunded"           => Ok(OrderStatus::Refunded),
            other                => Err(format!("Unknown order status: {other}")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderItem {
    pub id:         Uuid,
    pub order_id:   Uuid,
    pub product_id: Uuid,
    pub vendor_id:  Uuid,
    pub quantity:   i32,
    pub unit_price: Decimal,
}

impl OrderItem {
    pub fn subtotal(&self) -> Decimal {
        self.unit_price * Decimal::from(self.quantity)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    pub id:                       Uuid,
    pub customer_id:              Uuid,
    pub items:                    Vec<OrderItem>,
    pub status:                   OrderStatus,
    pub total_amount:             Decimal,
    pub stripe_payment_intent_id: Option<String>,
    pub shipping_address:         String,
    pub created_at:               DateTime<Utc>,
    pub updated_at:               DateTime<Utc>,
}

impl Order {
    pub fn new(
        id:               Uuid,
        customer_id:      Uuid,
        items:            Vec<OrderItem>,
        shipping_address: String,
    ) -> Self {
        let total_amount: Decimal = items.iter().map(|i| i.subtotal()).sum();
        let now = Utc::now();
        Self {
            id,
            customer_id,
            items,
            status: OrderStatus::Pending,
            total_amount,
            stripe_payment_intent_id: None,
            shipping_address,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn can_cancel(&self) -> bool {
        matches!(self.status, OrderStatus::Pending | OrderStatus::PaymentProcessing)
    }
}
