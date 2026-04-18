use async_trait::async_trait;
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait,
    PaginatorTrait, QueryFilter, QueryOrder, TransactionTrait,
};
use uuid::Uuid;

use crate::{
    domain::{
        entities::order::{Order, OrderItem, OrderStatus},
        errors::DomainError,
        repositories::OrderRepository,
    },
    infrastructure::database::models::{
        order_item_model::{self, Entity as OrderItemEntity},
        order_model::{self, Entity as OrderEntity},
        product_model::{self, Entity as ProductEntity},
    },
};

pub struct OrderRepositoryImpl {
    db: DatabaseConnection,
}

impl OrderRepositoryImpl {
    pub fn new(db: DatabaseConnection) -> Self { Self { db } }
}

fn item_to_domain(m: order_item_model::Model) -> OrderItem {
    OrderItem {
        id:         m.id,
        order_id:   m.order_id,
        product_id: m.product_id,
        vendor_id:  m.vendor_id,
        quantity:   m.quantity,
        unit_price: m.unit_price,
    }
}

fn order_to_domain(m: order_model::Model, items: Vec<OrderItem>) -> Result<Order, DomainError> {
    Ok(Order {
        id:                       m.id,
        customer_id:              m.customer_id,
        items,
        status:                   OrderStatus::try_from(m.status).map_err(DomainError::Validation)?,
        total_amount:             m.total_amount,
        stripe_payment_intent_id: m.stripe_payment_intent_id,
        shipping_address:         m.shipping_address,
        created_at:               m.created_at,
        updated_at:               m.updated_at,
    })
}

fn order_to_active(o: &Order) -> order_model::ActiveModel {
    order_model::ActiveModel {
        id:                       Set(o.id),
        customer_id:              Set(o.customer_id),
        status:                   Set(o.status.to_string()),
        total_amount:             Set(o.total_amount),
        stripe_payment_intent_id: Set(o.stripe_payment_intent_id.clone()),
        shipping_address:         Set(o.shipping_address.clone()),
        created_at:               Set(o.created_at.into()),
        updated_at:               Set(o.updated_at.into()),
    }
}

// ── Trait impl ────────────────────────────────────────────────────────────────

#[async_trait]
impl OrderRepository for OrderRepositoryImpl {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Order>, DomainError> {
        let Some(m) = OrderEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?
        else {
            return Ok(None);
        };
        let items = self.find_items_by_order_id(id).await?;
        Ok(Some(order_to_domain(m, items)?))
    }

    async fn find_by_customer_id(
        &self,
        customer_id: Uuid,
        page:        u64,
        per_page:    u64,
    ) -> Result<Vec<Order>, DomainError> {
        let models = OrderEntity::find()
            .filter(order_model::Column::CustomerId.eq(customer_id))
            .order_by_desc(order_model::Column::CreatedAt)
            .paginate(&self.db, per_page)
            .fetch_page(page - 1)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;

        let mut result = Vec::new();
        for m in models {
            let items = self.find_items_by_order_id(m.id).await?;
            result.push(order_to_domain(m, items)?);
        }
        Ok(result)
    }

    async fn find_items_by_order_id(&self, order_id: Uuid) -> Result<Vec<OrderItem>, DomainError> {
        OrderItemEntity::find()
            .filter(order_item_model::Column::OrderId.eq(order_id))
            .all(&self.db)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))
            .map(|ms| ms.into_iter().map(item_to_domain).collect())
    }

    /// Saves the order header + all items in one transaction,
    /// atomically decrementing product stock.
    async fn save(&self, order: &Order) -> Result<Order, DomainError> {
        let txn = self.db.begin().await.map_err(|e| DomainError::Repository(e.to_string()))?;

        // 1. Insert order header
        order_to_active(order)
            .insert(&txn)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;

        // 2. Insert items + decrement stock
        for item in &order.items {
            order_item_model::ActiveModel {
                id:         Set(item.id),
                order_id:   Set(order.id),
                product_id: Set(item.product_id),
                vendor_id:  Set(item.vendor_id),
                quantity:   Set(item.quantity),
                unit_price: Set(item.unit_price),
            }
            .insert(&txn)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;

            // Fetch product inside the transaction for a consistent read
            let product = ProductEntity::find_by_id(item.product_id)
                .one(&txn)
                .await
                .map_err(|e| DomainError::Repository(e.to_string()))?
                .ok_or_else(|| DomainError::NotFound(format!("Product {} vanished", item.product_id)))?;

            let new_stock = product.stock - item.quantity;
            if new_stock < 0 {
                txn.rollback().await.ok();
                return Err(DomainError::InsufficientStock(format!(
                    "Product '{}' only has {} units left",
                    product.name, product.stock
                )));
            }

            let mut pa: product_model::ActiveModel = product.into();
            pa.stock = Set(new_stock);
            if new_stock == 0 {
                pa.status = Set("out_of_stock".to_string());
            }
            pa.update(&txn).await.map_err(|e| DomainError::Repository(e.to_string()))?;
        }

        txn.commit().await.map_err(|e| DomainError::Repository(e.to_string()))?;

        self.find_by_id(order.id)
            .await?
            .ok_or_else(|| DomainError::Unexpected("Order missing after insert".to_string()))
    }

    async fn update(&self, order: &Order) -> Result<Order, DomainError> {
        order_to_active(order)
            .update(&self.db)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;

        self.find_by_id(order.id)
            .await?
            .ok_or_else(|| DomainError::Unexpected("Order missing after update".to_string()))
    }
}
