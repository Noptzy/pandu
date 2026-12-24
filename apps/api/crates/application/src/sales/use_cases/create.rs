use pandu_domain::calendar::business_date;
use pandu_domain::menu::MenuRepository;
use pandu_domain::ports::Clock;
use pandu_domain::sales::sale::{check_date, check_quantity, check_revenue};
use pandu_domain::sales::{
    Sale, SaleFacts, SaleFieldError, SaleRecord, SaleRepository, SaleWriteError, parse_date,
};
use uuid::Uuid;

use crate::auth::owner::AuthenticatedOwner;
use crate::sales::error::SalesError;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SaleInput {
    pub date: Option<String>,
    pub menu_item_id: Option<String>,
    pub quantity: Option<i64>,
    pub revenue: Option<i64>,
}

pub struct CreateSaleUseCase<M, S, C> {
    menu: M,
    sales: S,
    clock: C,
}

fn keep<T>(result: Result<T, SaleFieldError>, errors: &mut Vec<SaleFieldError>) -> Option<T> {
    result.map_err(|error| errors.push(error)).ok()
}

impl<M: MenuRepository, S: SaleRepository, C: Clock> CreateSaleUseCase<M, S, C> {
    pub const fn new(menu: M, sales: S, clock: C) -> Self {
        Self { menu, sales, clock }
    }

    pub async fn execute(
        &self,
        owner: &AuthenticatedOwner,
        input: SaleInput,
    ) -> Result<SaleRecord, SalesError> {
        let now = self.clock.now();
        let facts = facts_of(&input, business_date(now)).map_err(SalesError::InvalidInput)?;
        let item = self
            .menu
            .find(owner.business_id, facts.menu_item_id)
            .await?
            .ok_or(SalesError::UnknownMenuItem)?;
        let sale = Sale {
            id: Uuid::now_v7(),
            business_id: owner.business_id,
            facts,
            created_at: now,
        };
        self.sales
            .insert(&[sale])
            .await
            .map_err(|error| match error {
                SaleWriteError::UnknownMenuItem => SalesError::UnknownMenuItem,
                SaleWriteError::Storage(storage) => SalesError::Infrastructure(storage),
            })?;
        Ok(SaleRecord {
            sale,
            product_name: item.fields.name,
        })
    }
}

fn facts_of(input: &SaleInput, today: chrono::NaiveDate) -> Result<SaleFacts, Vec<SaleFieldError>> {
    let mut errors = Vec::new();
    let date = keep(
        input
            .date
            .as_deref()
            .and_then(parse_date)
            .ok_or(SaleFieldError::DateInvalid)
            .and_then(|date| check_date(date, today)),
        &mut errors,
    );
    let menu_item_id = keep(
        input
            .menu_item_id
            .as_deref()
            .and_then(|raw| Uuid::parse_str(raw).ok())
            .ok_or(SaleFieldError::MenuItemRequired),
        &mut errors,
    );
    let quantity = keep(
        check_quantity(input.quantity.unwrap_or_default()),
        &mut errors,
    );
    let revenue = keep(check_revenue(input.revenue.unwrap_or(-1)), &mut errors);
    match (date, menu_item_id, quantity, revenue) {
        (Some(date), Some(menu_item_id), Some(quantity), Some(revenue)) => Ok(SaleFacts {
            menu_item_id,
            date,
            quantity,
            revenue,
        }),
        _ => Err(errors),
    }
}
