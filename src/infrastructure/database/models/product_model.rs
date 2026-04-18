use rust_decimal::Decimal;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "products")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id:          Uuid,
    pub vendor_id:   Uuid,
    pub name:        String,
    pub description: String,
    #[sea_orm(column_type = "Decimal(Some((12, 2)))")]
    pub price:       Decimal,
    pub stock:       i32,
    pub status:      String,
    pub created_at:  DateTimeUtc,
    pub updated_at:  DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::vendor_model::Entity",
        from = "Column::VendorId",
        to = "super::vendor_model::Column::Id"
    )]
    Vendor,
    #[sea_orm(has_many = "super::order_item_model::Entity")]
    OrderItems,
}

impl Related<super::vendor_model::Entity> for Entity {
    fn to() -> RelationDef { Relation::Vendor.def() }
}

impl Related<super::order_item_model::Entity> for Entity {
    fn to() -> RelationDef { Relation::OrderItems.def() }
}

impl ActiveModelBehavior for ActiveModel {}
