use pandu_domain::menu::MenuItem;

use crate::paging::PageInfo;

#[derive(Debug, Clone, PartialEq)]
pub struct MenuItemView {
    pub item: MenuItem,
    pub sales_count: u64,
    pub daily_sales: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MenuPage {
    pub items: Vec<MenuItemView>,
    pub info: PageInfo,
}
