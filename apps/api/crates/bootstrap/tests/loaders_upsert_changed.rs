use pandu_bootstrap::loaders::upsert_changed::update_when_changed;
use pandu_infrastructure::db::entities::area_factor::{Column, Entity};
use sea_orm::sea_query::{PostgresQueryBuilder, Query};

#[test]
fn only_rows_whose_values_differ_are_updated() {
    let conflict = update_when_changed(
        [Column::AreaId, Column::Profile],
        &[Column::Confidence],
        Column::UpdatedAt,
    );

    let sql = Query::insert()
        .into_table(Entity)
        .columns([Column::Confidence])
        .values_panic(["tinggi".into()])
        .on_conflict(conflict)
        .to_string(PostgresQueryBuilder);

    assert!(
        sql.contains(
            r#"ON CONFLICT ("area_id", "profile") DO UPDATE SET "confidence" = "excluded"."confidence""#
        ),
        "{sql}"
    );
    assert!(sql.contains(r#""updated_at" = CURRENT_TIMESTAMP"#), "{sql}");
    assert!(sql.contains("IS DISTINCT FROM"), "{sql}");
}
