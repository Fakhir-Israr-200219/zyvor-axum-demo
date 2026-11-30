pub mod types;

use std::sync::Arc;
use zyvor::{
    entity::{Column, Entity, RelationKey, RelationLoader},
    field::Field,
    query::relation::{Relation, ManyToMany},
};

use super::post::PostModel;
use super::post::Post;
use super::tag::types::*;

#[derive(Debug, zyvor::serde::Serialize, zyvor::serde::Deserialize, sqlx::FromRow)]
pub struct TagModel {
    pub id: i32,
    pub name: String,
    #[sqlx(skip)]
    pub posts: Vec<Arc<PostModel>>,
}

pub struct Tag;

impl Entity for Tag {
    type Model = TagModel;
    const TABLE: &'static str = "tags";
    const COLUMNS: &'static [Column] = &[
        Column::new("id"),
        Column::new("name"),
    ];
}

impl Tag {
    #[allow(non_upper_case_globals)]
    pub const id: Field<Self, i32> = Field::new("id");

    #[allow(non_upper_case_globals)]
    pub const name: Field<Self, String> = Field::new("name");

    #[allow(non_upper_case_globals)]
    pub const posts: Relation<Self, Post, ManyToMany> =
        Relation::<Self, Post, ManyToMany>::many_to_many(
            Self::id,
            Post::id,
            "post_tags",
            Column::new("tag_id"),
            Column::new("post_id"),
        );

}

impl RelationKey for TagModel {
    fn relation_key(&self, column: Column) -> Option<i64> {
        match column.name() {
            "id" => Some(self.id as i64),
            _ => None,
        }
    }
}

impl RelationLoader<Arc<PostModel>> for TagModel {
    fn load_relation(&mut self, related: Vec<Arc<PostModel>>) {
        self.posts = related;
    }
}

