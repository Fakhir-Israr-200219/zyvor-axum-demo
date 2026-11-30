use serde::{Serialize, Deserialize};
use zyvor::value::BindValue;
use super::Tag;

#[derive(Debug, zyvor::serde::Serialize, zyvor::serde::Deserialize)]
pub struct TagCreate {
    pub name: String,
}

impl zyvor::executor::InsertData<Tag> for TagCreate {
    fn columns(&self) -> &'static [&'static str] {
        &["name"]
    }

    fn values(&self) -> Vec<zyvor::value::BindValue> {
        vec![
            zyvor::value::BindValue::String((&self.name).clone()),
        ]
    }
}

#[derive(Debug, zyvor::serde::Serialize, zyvor::serde::Deserialize)]
pub struct TagUpdate {
    pub name: Option<String>,
}

impl zyvor::executor::UpdateData<Tag> for TagUpdate {
    fn columns(&self) -> Vec<&'static str> {
        let mut columns = Vec::new();
        if self.name.is_some() {
            columns.push("name");
        }
        columns
    }

    fn values(&self) -> Vec<zyvor::value::BindValue> {
        let mut values = Vec::new();
        if let Some(value) = &self.name {
            values.push(zyvor::value::BindValue::String((value).clone()));
        }
        values
    }
}

