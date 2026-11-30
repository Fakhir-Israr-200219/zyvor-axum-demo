pub mod types;

use std::sync::Arc;
use zyvor::{
    entity::{Column, Entity, RelationKey, SingleRelationLoader},
    field::Field,
    query::relation::{Relation, ManyToOne},
};

use super::user::UserModel;
use super::user::User;
use super::user_profile::types::*;

#[derive(Debug, zyvor::serde::Serialize, zyvor::serde::Deserialize, sqlx::FromRow)]
pub struct UserProfileModel {
    pub id: i32,
    pub avatar: Option<String>,
    pub website: Option<String>,
    pub user_id: i32,
    #[sqlx(skip)]
    #[serde(skip)]
    pub user: Option<Arc<UserModel>>,
}

pub struct UserProfile;

impl Entity for UserProfile {
    type Model = UserProfileModel;
    const TABLE: &'static str = "user_profiles";
    const COLUMNS: &'static [Column] = &[
        Column::new("id"),
        Column::new("avatar"),
        Column::new("website"),
        Column::new("user_id"),
    ];
}

impl UserProfile {
    #[allow(non_upper_case_globals)]
    pub const id: Field<Self, i32> = Field::new("id");

    #[allow(non_upper_case_globals)]
    pub const avatar: Field<Self, Option<String>> = Field::new("avatar");

    #[allow(non_upper_case_globals)]
    pub const website: Field<Self, Option<String>> = Field::new("website");

    #[allow(non_upper_case_globals)]
    pub const user_id: Field<Self, i32> = Field::new("user_id");

    #[allow(non_upper_case_globals)]
    pub const user: Relation<Self, User, ManyToOne> = Relation::new(Self::user_id, User::id);

}

impl RelationKey for UserProfileModel {
    fn relation_key(&self, column: Column) -> Option<i64> {
        match column.name() {
            "id" => Some(self.id as i64),
            "user_id" => Some(self.user_id as i64),
            _ => None,
        }
    }
}

impl SingleRelationLoader<Arc<UserModel>> for UserProfileModel {
    fn load_relation(&mut self, related: Option<Arc<UserModel>>) {
        self.user = related;
    }
}

