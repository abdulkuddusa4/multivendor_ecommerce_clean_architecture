use async_trait::async_trait;
use sea_orm::{ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};
use uuid::Uuid;

use crate::{
    domain::{
        entities::payment::{Payment, PaymentStatus},
        errors::DomainError,
        repositories::PaymentRepository,
    },
    infrastructure::database::models::payment_model::{self, Entity as PaymentEntity},
};

pub struct PaymentRepositoryImpl {
    db: DatabaseConnection,
}

impl PaymentRepositoryImpl {
    pub fn new(db: DatabaseConnection) -> Self { Self { db } }
}

fn model_to_domain(m: payment_model::Model) -> Result<Payment, DomainError> {
    Ok(Payment {
        id:                       m.id,
        order_id:                 m.order_id,
        stripe_payment_intent_id: m.stripe_payment_intent_id,
        client_secret:            m.client_secret,
        amount:                   m.amount,
        currency:                 m.currency,
        status:                   PaymentStatus::try_from(m.status).map_err(DomainError::Validation)?,
        created_at:               m.created_at,
        updated_at:               m.updated_at,
    })
}

fn domain_to_active(p: &Payment) -> payment_model::ActiveModel {
    payment_model::ActiveModel {
        id:                       Set(p.id),
        order_id:                 Set(p.order_id),
        stripe_payment_intent_id: Set(p.stripe_payment_intent_id.clone()),
        client_secret:            Set(p.client_secret.clone()),
        amount:                   Set(p.amount),
        currency:                 Set(p.currency.clone()),
        status:                   Set(p.status.to_string()),
        created_at:               Set(p.created_at.into()),
        updated_at:               Set(p.updated_at.into()),
    }
}

#[async_trait]
impl PaymentRepository for PaymentRepositoryImpl {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Payment>, DomainError> {
        let m = PaymentEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        m.map(model_to_domain).transpose()
    }

    async fn find_by_order_id(&self, order_id: Uuid) -> Result<Option<Payment>, DomainError> {
        let m = PaymentEntity::find()
            .filter(payment_model::Column::OrderId.eq(order_id))
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        m.map(model_to_domain).transpose()
    }

    async fn find_by_stripe_intent_id(&self, intent_id: &str) -> Result<Option<Payment>, DomainError> {
        let m = PaymentEntity::find()
            .filter(payment_model::Column::StripePaymentIntentId.eq(intent_id))
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        m.map(model_to_domain).transpose()
    }

    async fn save(&self, payment: &Payment) -> Result<Payment, DomainError> {
        let m = domain_to_active(payment)
            .insert(&self.db)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        model_to_domain(m)
    }

    async fn update(&self, payment: &Payment) -> Result<Payment, DomainError> {
        let m = domain_to_active(payment)
            .update(&self.db)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        model_to_domain(m)
    }
}
