use serde::{Serialize, Deserialize};
use zyvor::value::BindValue;
use super::User;

#[derive(Debug, zyvor::serde::Serialize, zyvor::serde::Deserialize)]
pub struct UserCreate {
    pub name: String,
    pub email: String,
    pub age: i32,
    pub bio: Option<String>,
}

impl zyvor::executor::InsertData<User> for UserCreate {
    fn columns(&self) -> &'static [&'static str] {
        &["name", "email", "age", "user_bio"]
    }

    fn values(&self) -> Vec<zyvor::value::BindValue> {
        vec![
            zyvor::value::BindValue::String((&self.name).clone()),
            zyvor::value::BindValue::String((&self.email).clone()),
            zyvor::value::BindValue::I64(i64::from(*(&self.age))),
            match &self.bio {
                Some(value) => zyvor::value::BindValue::String((value).clone()),
                None => zyvor::value::BindValue::Null,
            },
        ]
    }
}

#[derive(Debug, zyvor::serde::Serialize, zyvor::serde::Deserialize)]
pub struct UserUpdate {
    pub name: Option<String>,
    pub email: Option<String>,
    pub age: Option<i32>,
    pub bio: Option<Option<String>>,
    pub created_at: Option<zyvor::DateTime>,
}

impl zyvor::executor::UpdateData<User> for UserUpdate {
    fn columns(&self) -> Vec<&'static str> {
        let mut columns = Vec::new();
        if self.name.is_some() {
            columns.push("name");
        }
        if self.email.is_some() {
            columns.push("email");
        }
        if self.age.is_some() {
            columns.push("age");
        }
        if self.bio.is_some() {
            columns.push("user_bio");
        }
        if self.created_at.is_some() {
            columns.push("created_at");
        }
        columns
    }

    fn values(&self) -> Vec<zyvor::value::BindValue> {
        let mut values = Vec::new();
        if let Some(value) = &self.name {
            values.push(zyvor::value::BindValue::String((value).clone()));
        }
        if let Some(value) = &self.email {
            values.push(zyvor::value::BindValue::String((value).clone()));
        }
        if let Some(value) = &self.age {
            values.push(zyvor::value::BindValue::I64(i64::from(*(value))));
        }
        if let Some(value) = &self.bio {
            match value {
                Some(value) => values.push(zyvor::value::BindValue::String((value).clone())),
                None => values.push(zyvor::value::BindValue::Null),
            }
        }
        if let Some(value) = &self.created_at {
            values.push(zyvor::value::BindValue::DateTime((value).into_inner()));
        }
        values
    }
}

