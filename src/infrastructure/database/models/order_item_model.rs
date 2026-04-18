use rust_decimal::Decimal;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "order_items")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id:         Uuid,
    pub order_id:   Uuid,
    pub product_id: Uuid,
    pub vendor_id:  Uuid,
    pub quantity:   i32,
    #[sea_orm(column_type = "Decimal(Some((12, 2)))")]
    pub unit_price: Decimal,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::order_model::Entity",
        from       = "Column::OrderId",
        to         = "super::order_model::Column::Id"
    )]
    Order,
    #[sea_orm(
        belongs_to = "super::product_model::Entity",
        from       = "Column::ProductId",
        to         = "super::product_model::Column::Id"
    )]
    Product,
    #[sea_orm(
        belongs_to = "super::vendor_model::Entity",
        from       = "Column::VendorId",
        to         = "super::vendor_model::Column::Id"
    )]
    Vendor,
}

impl Related<super::order_model::Entity> for Entity {
    fn to() -> RelationDef { Relation::Order.def() }
}
impl Related<super::product_model::Entity> for Entity {
    fn to() -> RelationDef { Relation::Product.def() }
}
impl Related<super::vendor_model::Entity> for Entity {
    fn to() -> RelationDef { Relation::Vendor.def() }
}

impl ActiveModelBehavior for ActiveModel {}
