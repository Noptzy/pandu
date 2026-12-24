use pandu_domain::calendar::business_date;
use pandu_domain::menu::MenuRepository;
use pandu_domain::ports::{
    Clock, ImportStore, MAX_DATA_ROWS, PREVIEW_TTL, PendingImport, SheetError, SheetReader,
};
use pandu_domain::sales::{SaleRange, SaleRepository};

use crate::auth::owner::AuthenticatedOwner;
use crate::sales::error::{ImportError, SalesError};
use crate::sales::import::{Columns, ImportPreview, ImportSummary, Parsed, classify};

pub struct PreviewImportUseCase<M, S, R, P, C> {
    menu: M,
    sales: S,
    reader: R,
    previews: P,
    clock: C,
}

impl<M, S, R, P, C> PreviewImportUseCase<M, S, R, P, C>
where
    M: MenuRepository,
    S: SaleRepository,
    R: SheetReader,
    P: ImportStore,
    C: Clock,
{
    pub const fn new(menu: M, sales: S, reader: R, previews: P, clock: C) -> Self {
        Self {
            menu,
            sales,
            reader,
            previews,
            clock,
        }
    }

    pub async fn execute(
        &self,
        owner: &AuthenticatedOwner,
        file_name: &str,
        content_base64: &str,
    ) -> Result<ImportPreview, SalesError> {
        let table = self
            .reader
            .read(file_name, content_base64)
            .await
            .map_err(ImportError::Sheet)?;
        let (header, data) = table.split_first().ok_or(ImportError::Empty)?;
        let columns = Columns::locate(header).map_err(ImportError::MissingColumns)?;
        if data.is_empty() {
            return Err(ImportError::Empty.into());
        }
        if data.len() > MAX_DATA_ROWS {
            return Err(ImportError::Sheet(SheetError::TooManyRows).into());
        }
        let menu = self.menu.list(owner.business_id).await?;
        let now = self.clock.now();
        let parsed = Parsed::new(data, columns, &menu, business_date(now));
        let stored = match parsed.date_span() {
            Some((from, to)) => {
                self.sales
                    .facts_between(owner.business_id, SaleRange { from, to })
                    .await?
            }
            None => Vec::new(),
        };
        let (rows, valid) = classify(parsed, &stored);
        let expires_at = now + PREVIEW_TTL;
        let pending = PendingImport {
            rows: valid,
            expires_at,
        };
        let token = self
            .previews
            .put(owner.business_id, &pending, PREVIEW_TTL)
            .await?;
        Ok(ImportPreview {
            token,
            summary: ImportSummary::of(&rows),
            rows,
            expires_at,
        })
    }
}
