use chrono::{Datelike, NaiveDate};
use pandu_domain::sales::{SaleRange, SaleRepository};

use crate::auth::owner::AuthenticatedOwner;
use crate::paging::{COUNT_CAP, PageRequest};
use crate::sales::error::{RangeIssue, SalesError};
use crate::sales::views::SalePage;

const FIRST_YEAR: i32 = 1900;
const LAST_YEAR: i32 = 9999;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SaleListInput {
    pub from: Option<String>,
    pub to: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

pub struct ListSalesUseCase<S> {
    sales: S,
}

fn bound(
    raw: Option<&str>,
    fallback: NaiveDate,
    issue: RangeIssue,
) -> Result<NaiveDate, RangeIssue> {
    let Some(raw) = raw else {
        return Ok(fallback);
    };
    NaiveDate::parse_from_str(raw, "%Y-%m-%d")
        .ok()
        .filter(|date| (FIRST_YEAR..=LAST_YEAR).contains(&date.year()))
        .ok_or(issue)
}

fn range_of(input: &SaleListInput) -> Result<SaleRange, RangeIssue> {
    let first = NaiveDate::from_ymd_opt(FIRST_YEAR, 1, 1).unwrap_or(NaiveDate::MIN);
    let last = NaiveDate::from_ymd_opt(LAST_YEAR, 12, 31).unwrap_or(NaiveDate::MAX);
    let range = SaleRange {
        from: bound(input.from.as_deref(), first, RangeIssue::From)?,
        to: bound(input.to.as_deref(), last, RangeIssue::To)?,
    };
    if range.from > range.to {
        return Err(RangeIssue::Order);
    }
    Ok(range)
}

impl<S: SaleRepository> ListSalesUseCase<S> {
    pub const fn new(sales: S) -> Self {
        Self { sales }
    }

    pub async fn execute(
        &self,
        owner: &AuthenticatedOwner,
        input: SaleListInput,
    ) -> Result<SalePage, SalesError> {
        let range = range_of(&input)?;
        let page = PageRequest::new(input.page, input.page_size)?;
        let mut records = self
            .sales
            .page(owner.business_id, range, page.offset(), page.size() + 1)
            .await?;
        let size = usize::try_from(page.size()).unwrap_or(usize::MAX);
        let has_next = records.len() > size;
        records.truncate(size);
        let counted = self
            .sales
            .count(owner.business_id, range, COUNT_CAP)
            .await?;
        Ok(SalePage {
            records,
            info: page.info(counted, has_next),
        })
    }
}
