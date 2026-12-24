use chrono::Utc;
use pandu_domain::StorageError;
use pandu_domain::user::Account;
use pandu_domain::user::{Email, PasswordHash, PersonName, User};
use sea_orm::ActiveValue::Set;

use super::business_mapper::to_business;
use crate::db::entities::{business, user};

const UNREADABLE_USER: &str = "akun tersimpan tidak terbaca";
const ACCOUNT_WITHOUT_BUSINESS: &str = "akun tanpa usaha";

fn corrupt<E>(_: E) -> StorageError {
    StorageError::Corrupt(UNREADABLE_USER.to_owned())
}

pub fn to_user(model: &user::Model) -> Result<User, StorageError> {
    Ok(User::restore(
        model.id,
        PersonName::parse(&model.name).map_err(corrupt)?,
        Email::parse(&model.email).map_err(corrupt)?,
        PasswordHash::new(model.password_hash.clone()).map_err(corrupt)?,
        model.created_at.with_timezone(&Utc),
        model.updated_at.with_timezone(&Utc),
    ))
}

pub fn to_account(found: (user::Model, Option<business::Model>)) -> Result<Account, StorageError> {
    let (user_model, business_model) = found;
    let business_model =
        business_model.ok_or_else(|| StorageError::Corrupt(ACCOUNT_WITHOUT_BUSINESS.to_owned()))?;
    Ok(Account {
        user: to_user(&user_model)?,
        business: to_business(&business_model)?,
    })
}

#[must_use]
pub fn to_user_active_model(user: &User) -> user::ActiveModel {
    user::ActiveModel {
        id: Set(user.id()),
        name: Set(user.name().as_str().to_owned()),
        email: Set(user.email().as_str().to_owned()),
        password_hash: Set(user.password_hash().as_str().to_owned()),
        created_at: Set(user.created_at().fixed_offset()),
        updated_at: Set(user.updated_at().fixed_offset()),
    }
}
