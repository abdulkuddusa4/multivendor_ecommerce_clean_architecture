use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "users")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id:            Uuid,
    #[sea_orm(unique)]
    pub email:         String,
    pub password_hash: String,
    pub full_name:     String,
    pub role:          String,
    pub is_active:     bool,
    pub created_at:    DateTimeUtc,
    pub updated_at:    DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::vendor_model::Entity")]
    Vendors,
    #[sea_orm(has_many = "super::order_model::Entity")]
    Orders,
}

impl Related<super::vendor_model::Entity> for Entity {
    fn to() -> RelationDef { Relation::Vendors.def() }
}

impl Related<super::order_model::Entity> for Entity {
    fn to() -> RelationDef { Relation::Orders.def() }
}

impl ActiveModelBehavior for ActiveModel {}
