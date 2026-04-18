use rust_decimal::Decimal;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "payments")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id:                       Uuid,
    pub order_id:                 Uuid,
    #[sea_orm(unique)]
    pub stripe_payment_intent_id: String,
    pub client_secret:            Option<String>,
    #[sea_orm(column_type = "Decimal(Some((12, 2)))")]
    pub amount:                   Decimal,
    pub currency:                 String,
    pub status:                   String,
    pub created_at:               DateTimeUtc,
    pub updated_at:               DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::order_model::Entity",
        from       = "Column::OrderId",
        to         = "super::order_model::Column::Id"
    )]
    Order,
}

impl Related<super::order_model::Entity> for Entity {
    fn to() -> RelationDef { Relation::Order.def() }
}

impl ActiveModelBehavior for ActiveModel {}
