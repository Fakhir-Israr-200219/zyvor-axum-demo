use serde::{Serialize, Deserialize};
use zyvor::value::BindValue;
use super::UserProfile;

#[derive(Debug, zyvor::serde::Serialize, zyvor::serde::Deserialize)]
pub struct UserProfileCreate {
    pub avatar: Option<String>,
    pub website: Option<String>,
    pub user_id: i32,
}

impl zyvor::executor::InsertData<UserProfile> for UserProfileCreate {
    fn columns(&self) -> &'static [&'static str] {
        &["avatar", "website", "user_id"]
    }

    fn values(&self) -> Vec<zyvor::value::BindValue> {
        vec![
            match &self.avatar {
                Some(value) => zyvor::value::BindValue::String((value).clone()),
                None => zyvor::value::BindValue::Null,
            },
            match &self.website {
                Some(value) => zyvor::value::BindValue::String((value).clone()),
                None => zyvor::value::BindValue::Null,
            },
            zyvor::value::BindValue::I64(i64::from(*(&self.user_id))),
        ]
    }
}

#[derive(Debug, zyvor::serde::Serialize, zyvor::serde::Deserialize)]
pub struct UserProfileUpdate {
    pub avatar: Option<Option<String>>,
    pub website: Option<Option<String>>,
    pub user_id: Option<i32>,
}

impl zyvor::executor::UpdateData<UserProfile> for UserProfileUpdate {
    fn columns(&self) -> Vec<&'static str> {
        let mut columns = Vec::new();
        if self.avatar.is_some() {
            columns.push("avatar");
        }
        if self.website.is_some() {
            columns.push("website");
        }
        if self.user_id.is_some() {
            columns.push("user_id");
        }
        columns
    }

    fn values(&self) -> Vec<zyvor::value::BindValue> {
        let mut values = Vec::new();
        if let Some(value) = &self.avatar {
            match value {
                Some(value) => values.push(zyvor::value::BindValue::String((value).clone())),
                None => values.push(zyvor::value::BindValue::Null),
            }
        }
        if let Some(value) = &self.website {
            match value {
                Some(value) => values.push(zyvor::value::BindValue::String((value).clone())),
                None => values.push(zyvor::value::BindValue::Null),
            }
        }
        if let Some(value) = &self.user_id {
            values.push(zyvor::value::BindValue::I64(i64::from(*(value))));
        }
        values
    }
}

