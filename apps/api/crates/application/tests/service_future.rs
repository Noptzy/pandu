use pandu_application::ServiceFuture;
use pandu_application::area::AreaError;
use pandu_domain::StorageError;

fn answering(value: Result<u32, AreaError>) -> ServiceFuture<'static, u32, AreaError> {
    Box::pin(async move { value })
}

fn assert_send<T: Send>(_: &T) {}

#[tokio::test]
async fn a_boxed_future_resolves_to_its_value_or_its_error() {
    let error = AreaError::Infrastructure(StorageError::Unavailable);

    assert_eq!(answering(Ok(7)).await, Ok(7));
    assert_eq!(answering(Err(error.clone())).await, Err(error));
}

#[tokio::test]
async fn a_boxed_future_can_borrow_from_its_owner_and_is_send() {
    let owner = String::from("milik");
    let reference = &owner;
    let borrowed: ServiceFuture<'_, usize, AreaError> =
        Box::pin(async move { Ok(reference.len()) });

    assert_send(&borrowed);

    assert_eq!(borrowed.await, Ok(5));
}
