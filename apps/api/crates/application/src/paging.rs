use thiserror::Error;

pub const DEFAULT_PAGE_SIZE: u32 = 10;
pub const PAGE_SIZES: [u32; 4] = [10, 20, 50, 100];
pub const MAX_OFFSET: u64 = 10_000;
pub const COUNT_CAP: u64 = 10_001;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum PageError {
    #[error("nomor halaman harus 1 atau lebih")]
    Page,
    #[error("ukuran halaman tidak didukung")]
    Size,
    #[error("halaman terlalu jauh")]
    TooDeep,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageRequest {
    page: u32,
    size: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageInfo {
    pub page: u32,
    pub page_size: u32,
    pub total_pages: u64,
    pub total_items: u64,
    pub is_total_exact: bool,
    pub has_next: bool,
}

impl PageRequest {
    pub fn new(page: Option<u32>, size: Option<u32>) -> Result<Self, PageError> {
        let page = page.unwrap_or(1);
        let size = size.unwrap_or(DEFAULT_PAGE_SIZE);
        if page == 0 {
            return Err(PageError::Page);
        }
        if !PAGE_SIZES.contains(&size) {
            return Err(PageError::Size);
        }
        let request = Self { page, size };
        if request.offset() > MAX_OFFSET {
            return Err(PageError::TooDeep);
        }
        Ok(request)
    }

    #[must_use]
    pub fn offset(&self) -> u64 {
        u64::from(self.page - 1) * u64::from(self.size)
    }

    #[must_use]
    pub fn size(&self) -> u64 {
        u64::from(self.size)
    }

    #[must_use]
    pub fn info(&self, counted: u64, has_next: bool) -> PageInfo {
        let is_total_exact = counted < COUNT_CAP;
        let total_items = counted.min(COUNT_CAP - 1);
        PageInfo {
            page: self.page,
            page_size: self.size,
            total_pages: total_items.div_ceil(self.size()),
            total_items,
            is_total_exact,
            has_next,
        }
    }
}
