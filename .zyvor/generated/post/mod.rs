pub mod types;

use std::sync::Arc;
use zyvor::{
    entity::{Column, Entity, RelationKey, RelationLoader, SingleRelationLoader},
    field::Field,
    query::relation::{Relation, ManyToMany, ManyToOne},
};

use super::comment::CommentModel;
use super::comment::Comment;
use super::tag::TagModel;
use super::tag::Tag;
use super::user::UserModel;
use super::user::User;
use super::post::types::*;

#[derive(Debug, zyvor::serde::Serialize, zyvor::serde::Deserialize, sqlx::FromRow)]
pub struct PostModel {
    pub id: i32,
    pub title: String,
    pub content: Option<String>,
    pub published: bool,
    pub view_count: i32,
    pub user_id: i32,
    pub created_at: zyvor::DateTime,
    #[sqlx(skip)]
    #[serde(skip)]
    pub user: Option<Arc<UserModel>>,
    #[sqlx(skip)]
    pub comments: Vec<CommentModel>,
    #[sqlx(skip)]
    pub tags: Vec<Arc<TagModel>>,
}

pub struct Post;

impl Entity for Post {
    type Model = PostModel;
    const TABLE: &'static str = "posts";
    const COLUMNS: &'static [Column] = &[
        Column::new("id"),
        Column::new("title"),
        Column::new("content"),
        Column::new("published"),
        Column::new("view_count"),
        Column::new("user_id"),
        Column::new("created_at"),
    ];
}

impl Post {
    #[allow(non_upper_case_globals)]
    pub const id: Field<Self, i32> = Field::new("id");

    #[allow(non_upper_case_globals)]
    pub const title: Field<Self, String> = Field::new("title");

    #[allow(non_upper_case_globals)]
    pub const content: Field<Self, Option<String>> = Field::new("content");

    #[allow(non_upper_case_globals)]
    pub const published: Field<Self, bool> = Field::new("published");

    #[allow(non_upper_case_globals)]
    pub const view_count: Field<Self, i32> = Field::new("view_count");

    #[allow(non_upper_case_globals)]
    pub const user_id: Field<Self, i32> = Field::new("user_id");

    #[allow(non_upper_case_globals)]
    pub const created_at: Field<Self, zyvor::DateTime> = Field::new("created_at");

    #[allow(non_upper_case_globals)]
    pub const user: Relation<Self, User, ManyToOne> = Relation::new(Self::user_id, User::id);

    #[allow(non_upper_case_globals)]
    pub const tags: Relation<Self, Tag, ManyToMany> =
        Relation::<Self, Tag, ManyToMany>::many_to_many(
            Self::id,
            Tag::id,
            "post_tags",
            Column::new("post_id"),
            Column::new("tag_id"),
        );

    #[allow(non_upper_case_globals)]
    pub const comments: Relation<Self, Comment> = Relation::new(Self::id, Comment::post_id);

}

impl RelationKey for PostModel {
    fn relation_key(&self, column: Column) -> Option<i64> {
        match column.name() {
            "id" => Some(self.id as i64),
            "view_count" => Some(self.view_count as i64),
            "user_id" => Some(self.user_id as i64),
            _ => None,
        }
    }
}

impl SingleRelationLoader<Arc<UserModel>> for PostModel {
    fn load_relation(&mut self, related: Option<Arc<UserModel>>) {
        self.user = related;
    }
}

impl RelationLoader<Arc<TagModel>> for PostModel {
    fn load_relation(&mut self, related: Vec<Arc<TagModel>>) {
        self.tags = related;
    }
}

impl RelationLoader<CommentModel> for PostModel {
    fn load_relation(&mut self, related: Vec<CommentModel>) {
        self.comments = related;
    }
}

