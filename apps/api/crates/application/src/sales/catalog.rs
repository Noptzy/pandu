use pandu_domain::menu::MenuRepository;
use pandu_domain::ports::{Clock, ImportStore, SheetReader};
use pandu_domain::sales::{SaleRecord, SaleRepository};
use uuid::Uuid;

use crate::ServiceFuture;
use crate::auth::AuthenticatedOwner;
use crate::sales::import::ImportPreview;
use crate::sales::{
    CommitImportUseCase, CreateSaleUseCase, CurrentDuplicateSaleIdsUseCase, DeleteSaleUseCase,
    DuplicateSales, ListDuplicateSalesUseCase, ListSalesUseCase, PreviewImportUseCase, SaleInput,
    SaleListInput, SalePage, SalesError,
};

pub type SalesFuture<'a, T> = ServiceFuture<'a, T, SalesError>;

pub trait SalesCatalog: Send + Sync {
    fn list<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        input: SaleListInput,
    ) -> SalesFuture<'a, SalePage>;

    fn create<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        input: SaleInput,
    ) -> SalesFuture<'a, SaleRecord>;

    fn delete<'a>(&'a self, owner: &'a AuthenticatedOwner, id: Uuid) -> SalesFuture<'a, ()>;

    fn duplicates<'a>(&'a self, owner: &'a AuthenticatedOwner) -> SalesFuture<'a, DuplicateSales>;

    fn duplicate_ids<'a>(&'a self, owner: &'a AuthenticatedOwner) -> SalesFuture<'a, Vec<Uuid>>;

    fn preview<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        file_name: String,
        content_base64: String,
    ) -> SalesFuture<'a, ImportPreview>;

    fn commit<'a>(&'a self, owner: &'a AuthenticatedOwner, token: String)
    -> SalesFuture<'a, usize>;
}

pub struct SalesUseCases<M, S, R, P, C> {
    list: ListSalesUseCase<S>,
    create: CreateSaleUseCase<M, S, C>,
    delete: DeleteSaleUseCase<S>,
    duplicates: ListDuplicateSalesUseCase<S>,
    duplicate_ids: CurrentDuplicateSaleIdsUseCase<S>,
    preview: PreviewImportUseCase<M, S, R, P, C>,
    commit: CommitImportUseCase<S, P, C>,
}

impl<M, S, R, P, C> SalesUseCases<M, S, R, P, C>
where
    M: MenuRepository + Clone,
    S: SaleRepository + Clone,
    R: SheetReader,
    P: ImportStore + Clone,
    C: Clock + Clone,
{
    pub fn new(menu: M, sales: S, reader: R, previews: P, clock: C) -> Self {
        Self {
            list: ListSalesUseCase::new(sales.clone()),
            create: CreateSaleUseCase::new(menu.clone(), sales.clone(), clock.clone()),
            delete: DeleteSaleUseCase::new(sales.clone()),
            duplicates: ListDuplicateSalesUseCase::new(sales.clone()),
            duplicate_ids: CurrentDuplicateSaleIdsUseCase::new(sales.clone()),
            preview: PreviewImportUseCase::new(
                menu,
                sales.clone(),
                reader,
                previews.clone(),
                clock.clone(),
            ),
            commit: CommitImportUseCase::new(sales, previews, clock),
        }
    }
}

impl<M, S, R, P, C> SalesCatalog for SalesUseCases<M, S, R, P, C>
where
    M: MenuRepository,
    S: SaleRepository,
    R: SheetReader,
    P: ImportStore,
    C: Clock,
{
    fn list<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        input: SaleListInput,
    ) -> SalesFuture<'a, SalePage> {
        Box::pin(self.list.execute(owner, input))
    }

    fn create<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        input: SaleInput,
    ) -> SalesFuture<'a, SaleRecord> {
        Box::pin(self.create.execute(owner, input))
    }

    fn delete<'a>(&'a self, owner: &'a AuthenticatedOwner, id: Uuid) -> SalesFuture<'a, ()> {
        Box::pin(self.delete.execute(owner, id))
    }

    fn duplicates<'a>(&'a self, owner: &'a AuthenticatedOwner) -> SalesFuture<'a, DuplicateSales> {
        Box::pin(self.duplicates.execute(owner))
    }

    fn duplicate_ids<'a>(&'a self, owner: &'a AuthenticatedOwner) -> SalesFuture<'a, Vec<Uuid>> {
        Box::pin(self.duplicate_ids.execute(owner.business_id))
    }

    fn preview<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        file_name: String,
        content_base64: String,
    ) -> SalesFuture<'a, ImportPreview> {
        Box::pin(async move {
            self.preview
                .execute(owner, &file_name, &content_base64)
                .await
        })
    }

    fn commit<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        token: String,
    ) -> SalesFuture<'a, usize> {
        Box::pin(async move { self.commit.execute(owner, &token).await })
    }
}
