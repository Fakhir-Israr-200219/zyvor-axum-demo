use serde::{Serialize, Deserialize};
use zyvor::value::BindValue;
use super::Comment;

#[derive(Debug, zyvor::serde::Serialize, zyvor::serde::Deserialize)]
pub struct CommentCreate {
    pub body: String,
    pub post_id: i32,
    pub author_id: i32,
}

impl zyvor::executor::InsertData<Comment> for CommentCreate {
    fn columns(&self) -> &'static [&'static str] {
        &["body", "post_id", "author_id"]
    }

    fn values(&self) -> Vec<zyvor::value::BindValue> {
        vec![
            zyvor::value::BindValue::String((&self.body).clone()),
            zyvor::value::BindValue::I64(i64::from(*(&self.post_id))),
            zyvor::value::BindValue::I64(i64::from(*(&self.author_id))),
        ]
    }
}

#[derive(Debug, zyvor::serde::Serialize, zyvor::serde::Deserialize)]
pub struct CommentUpdate {
    pub body: Option<String>,
    pub post_id: Option<i32>,
    pub author_id: Option<i32>,
    pub created_at: Option<zyvor::DateTime>,
}

impl zyvor::executor::UpdateData<Comment> for CommentUpdate {
    fn columns(&self) -> Vec<&'static str> {
        let mut columns = Vec::new();
        if self.body.is_some() {
            columns.push("body");
        }
        if self.post_id.is_some() {
            columns.push("post_id");
        }
        if self.author_id.is_some() {
            columns.push("author_id");
        }
        if self.created_at.is_some() {
            columns.push("created_at");
        }
        columns
    }

    fn values(&self) -> Vec<zyvor::value::BindValue> {
        let mut values = Vec::new();
        if let Some(value) = &self.body {
            values.push(zyvor::value::BindValue::String((value).clone()));
        }
        if let Some(value) = &self.post_id {
            values.push(zyvor::value::BindValue::I64(i64::from(*(value))));
        }
        if let Some(value) = &self.author_id {
            values.push(zyvor::value::BindValue::I64(i64::from(*(value))));
        }
        if let Some(value) = &self.created_at {
            values.push(zyvor::value::BindValue::DateTime((value).into_inner()));
        }
        values
    }
}

