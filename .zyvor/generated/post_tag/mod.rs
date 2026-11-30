pub mod types;

use std::sync::Arc;
use zyvor::{
    entity::{Column, Entity, RelationKey, SingleRelationLoader},
    field::Field,
    query::relation::{Relation, ManyToOne},
};

use super::post::PostModel;
use super::post::Post;
use super::tag::TagModel;
use super::tag::Tag;
use super::post_tag::types::*;

#[derive(Debug, zyvor::serde::Serialize, zyvor::serde::Deserialize, sqlx::FromRow)]
pub struct PostTagModel {
    pub id: i32,
    pub post_id: i32,
    pub tag_id: i32,
    #[sqlx(skip)]
    pub post: Option<Arc<PostModel>>,
    #[sqlx(skip)]
    pub tag: Option<Arc<TagModel>>,
}

pub struct PostTag;

impl Entity for PostTag {
    type Model = PostTagModel;
    const TABLE: &'static str = "post_tags";
    const COLUMNS: &'static [Column] = &[
        Column::new("id"),
        Column::new("post_id"),
        Column::new("tag_id"),
    ];
}

impl PostTag {
    #[allow(non_upper_case_globals)]
    pub const id: Field<Self, i32> = Field::new("id");

    #[allow(non_upper_case_globals)]
    pub const post_id: Field<Self, i32> = Field::new("post_id");

    #[allow(non_upper_case_globals)]
    pub const tag_id: Field<Self, i32> = Field::new("tag_id");

    #[allow(non_upper_case_globals)]
    pub const post: Relation<Self, Post, ManyToOne> = Relation::new(Self::post_id, Post::id);

    #[allow(non_upper_case_globals)]
    pub const tag: Relation<Self, Tag, ManyToOne> = Relation::new(Self::tag_id, Tag::id);

}

impl RelationKey for PostTagModel {
    fn relation_key(&self, column: Column) -> Option<i64> {
        match column.name() {
            "id" => Some(self.id as i64),
            "post_id" => Some(self.post_id as i64),
            "tag_id" => Some(self.tag_id as i64),
            _ => None,
        }
    }
}

impl SingleRelationLoader<Arc<PostModel>> for PostTagModel {
    fn load_relation(&mut self, related: Option<Arc<PostModel>>) {
        self.post = related;
    }
}

impl SingleRelationLoader<Arc<TagModel>> for PostTagModel {
    fn load_relation(&mut self, related: Option<Arc<TagModel>>) {
        self.tag = related;
    }
}

