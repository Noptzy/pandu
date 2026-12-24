use axum::middleware::{from_fn, map_response};
use utoipa::openapi::path::{Operation, Parameter, ParameterBuilder, ParameterIn, PathItem};
use utoipa::openapi::{KnownFormat, ObjectBuilder, Required, SchemaFormat, Type};
use utoipa_axum::router::OpenApiRouter;

use crate::middleware::{answer_once, no_store, require_owner};
use crate::state::AppState;

pub fn owner_routes(mut routes: OpenApiRouter<AppState>) -> OpenApiRouter<AppState> {
    for item in routes.get_openapi_mut().paths.paths.values_mut() {
        for operation in changing_operations(item) {
            operation
                .parameters
                .get_or_insert_with(Vec::new)
                .push(idempotency_key().into());
        }
    }
    routes
        .route_layer(from_fn(answer_once))
        .route_layer(from_fn(require_owner))
        .layer(map_response(no_store))
}

fn changing_operations(item: &mut PathItem) -> impl Iterator<Item = &mut Operation> {
    [
        &mut item.post,
        &mut item.put,
        &mut item.patch,
        &mut item.delete,
    ]
    .into_iter()
    .filter_map(Option::as_mut)
}

fn idempotency_key() -> Parameter {
    ParameterBuilder::new()
        .name("Idempotency-Key")
        .parameter_in(ParameterIn::Header)
        .required(Required::False)
        .description(Some(
            "UUID buatan pemanggil. Permintaan berhasil dengan kunci yang sama tidak dijalankan dua kali selama 24 jam; jawaban pertamanya dikirim ulang. Kunci yang masih diproses atau dipakai untuk isian lain dijawab 409.",
        ))
        .schema(Some(
            ObjectBuilder::new()
                .schema_type(Type::String)
                .format(Some(SchemaFormat::KnownFormat(KnownFormat::Uuid))),
        ))
        .build()
}
