use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "vendors")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id:          Uuid,
    pub owner_id:    Uuid,
    pub name:        String,
    pub description: String,
    pub status:      String,
    pub created_at:  DateTimeUtc,
    pub updated_at:  DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::user_model::Entity",
        from = "Column::OwnerId",
        to = "super::user_model::Column::Id"
    )]
    Owner,
    #[sea_orm(has_many = "super::product_model::Entity")]
    Products,
}

impl Related<super::user_model::Entity> for Entity {
    fn to() -> RelationDef { Relation::Owner.def() }
}

impl Related<super::product_model::Entity> for Entity {
    fn to() -> RelationDef { Relation::Products.def() }
}

impl ActiveModelBehavior for ActiveModel {}
