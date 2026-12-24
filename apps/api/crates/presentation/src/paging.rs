use pandu_application::paging::PageInfo;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TotalledPageMeta {
    #[schema(example = 1)]
    pub page: u32,
    #[schema(example = 10)]
    pub page_size: u32,
    #[schema(example = 1)]
    pub total_pages: u64,
    #[schema(example = 8)]
    pub total_items: u64,
    #[schema(example = true)]
    pub is_total_exact: bool,
    #[schema(example = false)]
    pub has_next: bool,
}

impl From<PageInfo> for TotalledPageMeta {
    fn from(info: PageInfo) -> Self {
        Self {
            page: info.page,
            page_size: info.page_size,
            total_pages: info.total_pages,
            total_items: info.total_items,
            is_total_exact: info.is_total_exact,
            has_next: info.has_next,
        }
    }
}
