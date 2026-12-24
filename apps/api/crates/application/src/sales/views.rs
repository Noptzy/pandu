use pandu_domain::sales::SaleRecord;

use crate::paging::PageInfo;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SalePage {
    pub records: Vec<SaleRecord>,
    pub info: PageInfo,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateSales {
    pub count: u64,
    pub rows: Vec<SaleRecord>,
}
