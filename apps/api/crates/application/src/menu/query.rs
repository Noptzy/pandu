use std::cmp::Ordering;

use pandu_domain::menu::Category;
use thiserror::Error;

use super::views::{MenuItemView, MenuPage};
use crate::paging::{PageError, PageRequest};

pub const SEARCH_MAX_CHARS: usize = 100;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MenuListInput {
    pub search: Option<String>,
    pub category: Option<String>,
    pub sort: Option<String>,
    pub order: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum MenuQueryIssue {
    #[error("kata kunci terlalu panjang")]
    Search,
    #[error("kategori tidak dikenal")]
    Category,
    #[error("urutan tidak dikenal")]
    Sort,
    #[error("arah urutan tidak dikenal")]
    Order,
    #[error(transparent)]
    Page(#[from] PageError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuSort {
    CreatedAt,
    Name,
    Margin,
    DailySales,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortOrder {
    Ascending,
    Descending,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuSelection {
    needle: String,
    category: Option<Category>,
    sort: MenuSort,
    order: SortOrder,
    page: PageRequest,
}

impl MenuSelection {
    pub fn parse(input: &MenuListInput) -> Result<Self, MenuQueryIssue> {
        let needle = input.search.as_deref().unwrap_or_default().trim();
        if needle.chars().count() > SEARCH_MAX_CHARS {
            return Err(MenuQueryIssue::Search);
        }
        let category = input
            .category
            .as_deref()
            .map(str::parse)
            .transpose()
            .map_err(|_| MenuQueryIssue::Category)?;
        let sort = match input.sort.as_deref() {
            None | Some("createdAt") => MenuSort::CreatedAt,
            Some("name") => MenuSort::Name,
            Some("margin") => MenuSort::Margin,
            Some("dailySales") => MenuSort::DailySales,
            Some(_) => return Err(MenuQueryIssue::Sort),
        };
        let order = match input.order.as_deref() {
            None | Some("desc") => SortOrder::Descending,
            Some("asc") => SortOrder::Ascending,
            Some(_) => return Err(MenuQueryIssue::Order),
        };
        Ok(Self {
            needle: needle.to_lowercase(),
            category,
            sort,
            order,
            page: PageRequest::new(input.page, input.page_size)?,
        })
    }

    fn matches(&self, view: &MenuItemView) -> bool {
        let fields = &view.item.fields;
        self.category.is_none_or(|wanted| fields.category == wanted)
            && fields.name.to_lowercase().contains(&self.needle)
    }

    fn compare(&self, left: &MenuItemView, right: &MenuItemView) -> Ordering {
        let found = match self.sort {
            MenuSort::CreatedAt => left.item.created_at.cmp(&right.item.created_at),
            MenuSort::Name => left
                .item
                .fields
                .name
                .to_lowercase()
                .cmp(&right.item.fields.name.to_lowercase()),
            MenuSort::Margin => left.item.fields.margin().cmp(&right.item.fields.margin()),
            MenuSort::DailySales => left.daily_sales.total_cmp(&right.daily_sales),
        };
        let found = found.then_with(|| left.item.id.cmp(&right.item.id));
        match self.order {
            SortOrder::Ascending => found,
            SortOrder::Descending => found.reverse(),
        }
    }

    #[must_use]
    pub fn apply(&self, mut views: Vec<MenuItemView>) -> MenuPage {
        views.retain(|view| self.matches(view));
        views.sort_by(|left, right| self.compare(left, right));
        let total = views.len();
        let skipped = usize::try_from(self.page.offset()).unwrap_or(usize::MAX);
        let size = usize::try_from(self.page.size()).unwrap_or(usize::MAX);
        let items: Vec<MenuItemView> = views.into_iter().skip(skipped).take(size).collect();
        let has_next = total > skipped.saturating_add(size);
        MenuPage {
            items,
            info: self
                .page
                .info(u64::try_from(total).unwrap_or(u64::MAX), has_next),
        }
    }
}
