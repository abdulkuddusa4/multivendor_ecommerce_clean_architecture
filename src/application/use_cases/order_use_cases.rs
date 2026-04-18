use std::sync::Arc;
use uuid::Uuid;

use crate::{
    application::{
        dtos::{CreateOrderDto, OrderItemResponse, OrderResponse},
        errors::AppError,
    },
    domain::{
        entities::order::{Order, OrderItem, OrderStatus},
        repositories::{OrderRepository, ProductRepository},
    },
};

pub struct OrderUseCases {
    pub order_repo:   Arc<dyn OrderRepository>,
    pub product_repo: Arc<dyn ProductRepository>,
}

impl OrderUseCases {
    pub fn new(order_repo: Arc<dyn OrderRepository>, product_repo: Arc<dyn ProductRepository>) -> Self {
        Self { order_repo, product_repo }
    }

    pub async fn create(&self, customer_id: Uuid, dto: CreateOrderDto) -> Result<OrderResponse, AppError> {
        if dto.items.is_empty() {
            return Err(AppError::Validation("Order must have at least one item".to_string()));
        }

        let mut order_items = Vec::new();

        for item_dto in &dto.items {
            if item_dto.quantity <= 0 {
                return Err(AppError::Validation("Item quantity must be positive".to_string()));
            }

            let product = self
                .product_repo
                .find_by_id(item_dto.product_id)
                .await?
                .ok_or_else(|| AppError::NotFound(format!("Product {} not found", item_dto.product_id)))?;

            if !product.is_available() {
                return Err(AppError::Validation(format!("Product {} is not available", product.name)));
            }
            if product.stock < item_dto.quantity {
                return Err(AppError::Validation(format!(
                    "Insufficient stock for '{}': requested {}, available {}",
                    product.name, item_dto.quantity, product.stock
                )));
            }

            order_items.push(OrderItem {
                id:         Uuid::new_v4(),
                order_id:   Uuid::nil(), // filled in after order creation
                product_id: product.id,
                vendor_id:  product.vendor_id,
                quantity:   item_dto.quantity,
                unit_price: product.price,
            });
        }

        let order = Order::new(Uuid::new_v4(), customer_id, order_items, dto.shipping_address);

        // Patch order_id on each item
        let mut order = order;
        for item in order.items.iter_mut() {
            item.order_id = order.id;
        }

        // Persist — the repo impl handles deducting stock atomically
        let saved = self.order_repo.save(&order).await?;
        Ok(to_response(saved))
    }

    pub async fn get(&self, id: Uuid, requester_id: Uuid, is_admin: bool) -> Result<OrderResponse, AppError> {
        let order = self
            .order_repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Order {id} not found")))?;

        if !is_admin && order.customer_id != requester_id {
            return Err(AppError::Forbidden("Access denied".to_string()));
        }
        Ok(to_response(order))
    }

    pub async fn list_by_customer(
        &self,
        customer_id: Uuid,
        page:        u64,
        per_page:    u64,
    ) -> Result<Vec<OrderResponse>, AppError> {
        let orders = self.order_repo.find_by_customer_id(customer_id, page, per_page).await?;
        Ok(orders.into_iter().map(to_response).collect())
    }

    pub async fn cancel(&self, id: Uuid, requester_id: Uuid, is_admin: bool) -> Result<OrderResponse, AppError> {
        let mut order = self
            .order_repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Order {id} not found")))?;

        if !is_admin && order.customer_id != requester_id {
            return Err(AppError::Forbidden("Access denied".to_string()));
        }
        if !order.can_cancel() {
            return Err(AppError::Validation(format!(
                "Cannot cancel order in '{}' status", order.status
            )));
        }

        order.status     = OrderStatus::Cancelled;
        order.updated_at = chrono::Utc::now();
        let updated = self.order_repo.update(&order).await?;
        Ok(to_response(updated))
    }

    pub async fn mark_fulfilled(&self, id: Uuid, admin_id: Uuid) -> Result<OrderResponse, AppError> {
        let _ = admin_id; // ownership check would happen in middleware
        let mut order = self
            .order_repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Order {id} not found")))?;

        if order.status != OrderStatus::Paid {
            return Err(AppError::Validation("Only paid orders can be fulfilled".to_string()));
        }

        order.status     = OrderStatus::Fulfilled;
        order.updated_at = chrono::Utc::now();
        let updated = self.order_repo.update(&order).await?;
        Ok(to_response(updated))
    }
}

fn to_response(o: Order) -> OrderResponse {
    OrderResponse {
        id:                       o.id,
        customer_id:              o.customer_id,
        items:                    o.items.iter().map(|i| OrderItemResponse {
            id:         i.id,
            product_id: i.product_id,
            vendor_id:  i.vendor_id,
            quantity:   i.quantity,
            unit_price: i.unit_price,
            subtotal:   i.subtotal(),
        }).collect(),
        status:                   o.status.to_string(),
        total_amount:             o.total_amount,
        stripe_payment_intent_id: o.stripe_payment_intent_id,
        shipping_address:         o.shipping_address,
    }
}
