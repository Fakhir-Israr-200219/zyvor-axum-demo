pub mod types;

use std::sync::Arc;
use zyvor::{
    entity::{Column, Entity, RelationKey, RelationLoader, SingleRelationLoader},
    field::Field,
    query::relation::{Relation, OneToOne},
};

use super::post::PostModel;
use super::post::Post;
use super::user_profile::UserProfileModel;
use super::user_profile::UserProfile;
use super::user::types::*;

#[derive(Debug, zyvor::serde::Serialize, zyvor::serde::Deserialize, sqlx::FromRow)]
pub struct UserModel {
    pub id: i32,
    pub name: String,
    pub email: String,
    pub age: i32,
    #[sqlx(rename = "user_bio")]
    pub bio: Option<String>,
    pub created_at: zyvor::DateTime,
    #[sqlx(skip)]
    pub profile: Option<Arc<UserProfileModel>>,
    #[sqlx(skip)]
    pub posts: Vec<PostModel>,
}

pub struct User;

impl Entity for User {
    type Model = UserModel;
    const TABLE: &'static str = "users";
    const COLUMNS: &'static [Column] = &[
        Column::new("id"),
        Column::new("name"),
        Column::new("email"),
        Column::new("age"),
        Column::new("user_bio"),
        Column::new("created_at"),
    ];
}

impl User {
    #[allow(non_upper_case_globals)]
    pub const id: Field<Self, i32> = Field::new("id");

    #[allow(non_upper_case_globals)]
    pub const name: Field<Self, String> = Field::new("name");

    #[allow(non_upper_case_globals)]
    pub const email: Field<Self, String> = Field::new("email");

    #[allow(non_upper_case_globals)]
    pub const age: Field<Self, i32> = Field::new("age");

    #[allow(non_upper_case_globals)]
    pub const bio: Field<Self, Option<String>> = Field::new("user_bio");

    #[allow(non_upper_case_globals)]
    pub const created_at: Field<Self, zyvor::DateTime> = Field::new("created_at");

    #[allow(non_upper_case_globals)]
    pub const profile: Relation<Self, UserProfile, OneToOne> = Relation::new(Self::id, UserProfile::user_id);

    #[allow(non_upper_case_globals)]
    pub const posts: Relation<Self, Post> = Relation::new(Self::id, Post::user_id);

}

impl RelationKey for UserModel {
    fn relation_key(&self, column: Column) -> Option<i64> {
        match column.name() {
            "id" => Some(self.id as i64),
            "age" => Some(self.age as i64),
            _ => None,
        }
    }
}

impl SingleRelationLoader<Arc<UserProfileModel>> for UserModel {
    fn load_relation(&mut self, related: Option<Arc<UserProfileModel>>) {
        self.profile = related;
    }
}

impl RelationLoader<PostModel> for UserModel {
    fn load_relation(&mut self, related: Vec<PostModel>) {
        self.posts = related;
    }
}

