use serde::{Serialize, Deserialize};
use zyvor::value::BindValue;
use super::PostTag;

#[derive(Debug, zyvor::serde::Serialize, zyvor::serde::Deserialize)]
pub struct PostTagCreate {
    pub post_id: i32,
    pub tag_id: i32,
}

impl zyvor::executor::InsertData<PostTag> for PostTagCreate {
    fn columns(&self) -> &'static [&'static str] {
        &["post_id", "tag_id"]
    }

    fn values(&self) -> Vec<zyvor::value::BindValue> {
        vec![
            zyvor::value::BindValue::I64(i64::from(*(&self.post_id))),
            zyvor::value::BindValue::I64(i64::from(*(&self.tag_id))),
        ]
    }
}

#[derive(Debug, zyvor::serde::Serialize, zyvor::serde::Deserialize)]
pub struct PostTagUpdate {
    pub post_id: Option<i32>,
    pub tag_id: Option<i32>,
}

impl zyvor::executor::UpdateData<PostTag> for PostTagUpdate {
    fn columns(&self) -> Vec<&'static str> {
        let mut columns = Vec::new();
        if self.post_id.is_some() {
            columns.push("post_id");
        }
        if self.tag_id.is_some() {
            columns.push("tag_id");
        }
        columns
    }

    fn values(&self) -> Vec<zyvor::value::BindValue> {
        let mut values = Vec::new();
        if let Some(value) = &self.post_id {
            values.push(zyvor::value::BindValue::I64(i64::from(*(value))));
        }
        if let Some(value) = &self.tag_id {
            values.push(zyvor::value::BindValue::I64(i64::from(*(value))));
        }
        values
    }
}

