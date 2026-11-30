use serde::{Serialize, Deserialize};
use zyvor::value::BindValue;
use super::Post;

#[derive(Debug, zyvor::serde::Serialize, zyvor::serde::Deserialize)]
pub struct PostCreate {
    pub title: String,
    pub content: Option<String>,
    pub published: bool,
    pub view_count: i32,
    pub user_id: i32,
}

impl zyvor::executor::InsertData<Post> for PostCreate {
    fn columns(&self) -> &'static [&'static str] {
        &["title", "content", "published", "view_count", "user_id"]
    }

    fn values(&self) -> Vec<zyvor::value::BindValue> {
        vec![
            zyvor::value::BindValue::String((&self.title).clone()),
            match &self.content {
                Some(value) => zyvor::value::BindValue::String((value).clone()),
                None => zyvor::value::BindValue::Null,
            },
            zyvor::value::BindValue::Boolean(*(&self.published)),
            zyvor::value::BindValue::I64(i64::from(*(&self.view_count))),
            zyvor::value::BindValue::I64(i64::from(*(&self.user_id))),
        ]
    }
}

#[derive(Debug, zyvor::serde::Serialize, zyvor::serde::Deserialize)]
pub struct PostUpdate {
    pub title: Option<String>,
    pub content: Option<Option<String>>,
    pub published: Option<bool>,
    pub view_count: Option<i32>,
    pub user_id: Option<i32>,
    pub created_at: Option<zyvor::DateTime>,
}

impl zyvor::executor::UpdateData<Post> for PostUpdate {
    fn columns(&self) -> Vec<&'static str> {
        let mut columns = Vec::new();
        if self.title.is_some() {
            columns.push("title");
        }
        if self.content.is_some() {
            columns.push("content");
        }
        if self.published.is_some() {
            columns.push("published");
        }
        if self.view_count.is_some() {
            columns.push("view_count");
        }
        if self.user_id.is_some() {
            columns.push("user_id");
        }
        if self.created_at.is_some() {
            columns.push("created_at");
        }
        columns
    }

    fn values(&self) -> Vec<zyvor::value::BindValue> {
        let mut values = Vec::new();
        if let Some(value) = &self.title {
            values.push(zyvor::value::BindValue::String((value).clone()));
        }
        if let Some(value) = &self.content {
            match value {
                Some(value) => values.push(zyvor::value::BindValue::String((value).clone())),
                None => values.push(zyvor::value::BindValue::Null),
            }
        }
        if let Some(value) = &self.published {
            values.push(zyvor::value::BindValue::Boolean(*(value)));
        }
        if let Some(value) = &self.view_count {
            values.push(zyvor::value::BindValue::I64(i64::from(*(value))));
        }
        if let Some(value) = &self.user_id {
            values.push(zyvor::value::BindValue::I64(i64::from(*(value))));
        }
        if let Some(value) = &self.created_at {
            values.push(zyvor::value::BindValue::DateTime((value).into_inner()));
        }
        values
    }
}

