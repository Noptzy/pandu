use std::collections::BTreeSet;
use std::str::FromStr;

use pandu_domain::business::{
    BusinessName, BusinessStage, CustomerSegment, FnbType, PriceRange, WelcomeProfile,
};

use super::commands::UpdateBusinessCommand;
use super::error::{BusinessError, InvalidAnswer};

pub const MAX_CUSTOMER_ANSWERS: usize = 16;

pub struct Answers {
    pub name: BusinessName,
    pub profile: WelcomeProfile,
}

fn parse_area(
    area_id: Option<i32>,
    stage: Option<&BusinessStage>,
) -> Result<Option<u16>, InvalidAnswer> {
    let area = area_id
        .map(|raw| {
            i16::try_from(raw)
                .ok()
                .and_then(|small| u16::try_from(small).ok())
                .ok_or(InvalidAnswer::AreaOutOfRange)
        })
        .transpose()?;
    match (stage.map(|stage| stage.needs_current_area()), area) {
        (Some(true), None) => Err(InvalidAnswer::AreaRequired),
        (Some(false), Some(_)) => Err(InvalidAnswer::AreaNotAllowed),
        _ => Ok(area),
    }
}

fn parse_customers(raw: &[String]) -> Result<BTreeSet<CustomerSegment>, Vec<InvalidAnswer>> {
    if raw.len() > MAX_CUSTOMER_ANSWERS {
        return Err(vec![InvalidAnswer::TooManyCustomers]);
    }
    let parsed: Vec<_> = raw
        .iter()
        .map(|value| CustomerSegment::from_str(value).map_err(InvalidAnswer::Customer))
        .collect();
    let errors: Vec<_> = parsed
        .iter()
        .filter_map(|item| item.clone().err())
        .collect();
    if errors.is_empty() {
        Ok(parsed.into_iter().flatten().collect())
    } else {
        Err(errors)
    }
}

impl Answers {
    pub fn parse(command: &UpdateBusinessCommand) -> Result<Self, BusinessError> {
        let mut errors = Vec::new();
        let name = BusinessName::parse(&command.name)
            .map_err(|error| errors.push(InvalidAnswer::Name(error)))
            .ok();
        let stage = BusinessStage::from_str(&command.stage)
            .map_err(|error| errors.push(InvalidAnswer::Stage(error)))
            .ok();
        let current_area = parse_area(command.area_id, stage.as_ref())
            .map_err(|error| errors.push(error))
            .ok()
            .flatten();
        let fnb_type = FnbType::from_str(&command.fnb_type)
            .map_err(|error| errors.push(InvalidAnswer::FnbType(error)))
            .ok();
        let customers = parse_customers(&command.customers)
            .map_err(|found| errors.extend(found))
            .ok();
        let price_range = PriceRange::from_str(&command.price_range)
            .map_err(|error| errors.push(InvalidAnswer::PriceRange(error)))
            .ok();
        match (name, stage, fnb_type, customers, price_range) {
            (Some(name), Some(stage), Some(fnb_type), Some(customers), Some(price_range))
                if errors.is_empty() =>
            {
                Ok(Self {
                    name,
                    profile: WelcomeProfile {
                        stage: Some(stage),
                        current_area,
                        fnb_type: Some(fnb_type),
                        customers: Some(customers),
                        price_range: Some(price_range),
                    },
                })
            }
            _ => Err(BusinessError::InvalidInput(errors)),
        }
    }
}
