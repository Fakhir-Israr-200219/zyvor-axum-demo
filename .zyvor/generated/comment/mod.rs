pub mod types;

use std::sync::Arc;
use zyvor::{
    entity::{Column, Entity, RelationKey, SingleRelationLoader},
    field::Field,
    query::relation::{Relation, ManyToOne},
};

use super::post::PostModel;
use super::post::Post;
use super::user::UserModel;
use super::user::User;
use super::comment::types::*;

#[derive(Debug, zyvor::serde::Serialize, zyvor::serde::Deserialize, sqlx::FromRow)]
pub struct CommentModel {
    pub id: i32,
    pub body: String,
    pub post_id: i32,
    pub author_id: i32,
    pub created_at: zyvor::DateTime,
    #[sqlx(skip)]
    #[serde(skip)]
    pub post: Option<Arc<PostModel>>,
    #[sqlx(skip)]
    pub author: Option<Arc<UserModel>>,
}

pub struct Comment;

impl Entity for Comment {
    type Model = CommentModel;
    const TABLE: &'static str = "comments";
    const COLUMNS: &'static [Column] = &[
        Column::new("id"),
        Column::new("body"),
        Column::new("post_id"),
        Column::new("author_id"),
        Column::new("created_at"),
    ];
}

impl Comment {
    #[allow(non_upper_case_globals)]
    pub const id: Field<Self, i32> = Field::new("id");

    #[allow(non_upper_case_globals)]
    pub const body: Field<Self, String> = Field::new("body");

    #[allow(non_upper_case_globals)]
    pub const post_id: Field<Self, i32> = Field::new("post_id");

    #[allow(non_upper_case_globals)]
    pub const author_id: Field<Self, i32> = Field::new("author_id");

    #[allow(non_upper_case_globals)]
    pub const created_at: Field<Self, zyvor::DateTime> = Field::new("created_at");

    #[allow(non_upper_case_globals)]
    pub const post: Relation<Self, Post, ManyToOne> = Relation::new(Self::post_id, Post::id);

    #[allow(non_upper_case_globals)]
    pub const author: Relation<Self, User, ManyToOne> = Relation::new(Self::author_id, User::id);

}

impl RelationKey for CommentModel {
    fn relation_key(&self, column: Column) -> Option<i64> {
        match column.name() {
            "id" => Some(self.id as i64),
            "post_id" => Some(self.post_id as i64),
            "author_id" => Some(self.author_id as i64),
            _ => None,
        }
    }
}

impl SingleRelationLoader<Arc<PostModel>> for CommentModel {
    fn load_relation(&mut self, related: Option<Arc<PostModel>>) {
        self.post = related;
    }
}

impl SingleRelationLoader<Arc<UserModel>> for CommentModel {
    fn load_relation(&mut self, related: Option<Arc<UserModel>>) {
        self.author = related;
    }
}

