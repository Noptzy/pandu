use std::collections::BTreeSet;
use std::str::FromStr;

use chrono::Utc;
use pandu_domain::StorageError;
use pandu_domain::business::{
    Business, BusinessName, BusinessStage, CustomerSegment, FnbType, PriceRange, WelcomeProfile,
};
use sea_orm::ActiveValue::Set;
use sea_orm::prelude::Json;
use serde_json::json;

use crate::db::entities::business;

const UNREADABLE_BUSINESS: &str = "usaha tersimpan tidak terbaca";

fn corrupt<E>(_: E) -> StorageError {
    StorageError::Corrupt(UNREADABLE_BUSINESS.to_owned())
}

fn parse_customers(value: &Json) -> Result<BTreeSet<CustomerSegment>, StorageError> {
    value
        .as_array()
        .ok_or_else(|| corrupt(()))?
        .iter()
        .map(|item| {
            item.as_str()
                .ok_or_else(|| corrupt(()))
                .and_then(|key| CustomerSegment::from_str(key).map_err(corrupt))
        })
        .collect()
}

fn to_profile(model: &business::Model) -> Result<WelcomeProfile, StorageError> {
    Ok(WelcomeProfile {
        stage: model
            .stage
            .as_deref()
            .map(BusinessStage::from_str)
            .transpose()
            .map_err(corrupt)?,
        current_area: model
            .area_id
            .map(u16::try_from)
            .transpose()
            .map_err(corrupt)?,
        fnb_type: model
            .fnb_type
            .as_deref()
            .map(FnbType::from_str)
            .transpose()
            .map_err(corrupt)?,
        customers: model.customers.as_ref().map(parse_customers).transpose()?,
        price_range: model
            .price_range
            .as_deref()
            .map(PriceRange::from_str)
            .transpose()
            .map_err(corrupt)?,
    })
}

pub fn to_business(model: &business::Model) -> Result<Business, StorageError> {
    Ok(Business::restore(
        model.id,
        model.owner_id,
        BusinessName::parse(&model.name).map_err(corrupt)?,
        to_profile(model)?,
        model.created_at.with_timezone(&Utc),
        model.updated_at.with_timezone(&Utc),
    ))
}

fn customers_column(profile: &WelcomeProfile) -> Option<Json> {
    profile.customers.as_ref().map(|customers| {
        json!(
            customers
                .iter()
                .map(|customer| customer.as_str())
                .collect::<Vec<_>>()
        )
    })
}

pub fn to_active_model(business: &Business) -> Result<business::ActiveModel, StorageError> {
    let profile = business.profile();
    Ok(business::ActiveModel {
        id: Set(business.id()),
        owner_id: Set(business.owner_id()),
        name: Set(business.name().as_str().to_owned()),
        stage: Set(profile.stage.map(|stage| stage.as_str().to_owned())),
        area_id: Set(profile
            .current_area
            .map(i16::try_from)
            .transpose()
            .map_err(corrupt)?),
        fnb_type: Set(profile.fnb_type.map(|kind| kind.as_str().to_owned())),
        customers: Set(customers_column(profile)),
        price_range: Set(profile.price_range.map(|range| range.as_str().to_owned())),
        created_at: Set(business.created_at().fixed_offset()),
        updated_at: Set(business.updated_at().fixed_offset()),
    })
}
