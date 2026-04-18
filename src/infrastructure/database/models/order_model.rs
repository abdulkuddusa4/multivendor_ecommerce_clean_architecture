use rust_decimal::Decimal;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "orders")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id:                       Uuid,
    pub customer_id:              Uuid,
    pub status:                   String,
    #[sea_orm(column_type = "Decimal(Some((12, 2)))")]
    pub total_amount:             Decimal,
    pub stripe_payment_intent_id: Option<String>,
    pub shipping_address:         String,
    pub created_at:               DateTimeUtc,
    pub updated_at:               DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::user_model::Entity",
        from       = "Column::CustomerId",
        to         = "super::user_model::Column::Id"
    )]
    Customer,
    #[sea_orm(has_many = "super::order_item_model::Entity")]
    OrderItems,
    #[sea_orm(has_one = "super::payment_model::Entity")]
    Payment,
}

impl Related<super::user_model::Entity> for Entity {
    fn to() -> RelationDef { Relation::Customer.def() }
}
impl Related<super::order_item_model::Entity> for Entity {
    fn to() -> RelationDef { Relation::OrderItems.def() }
}
impl Related<super::payment_model::Entity> for Entity {
    fn to() -> RelationDef { Relation::Payment.def() }
}

impl ActiveModelBehavior for ActiveModel {}
