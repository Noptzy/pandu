use pandu_migration::Migrator;
use sea_orm_migration::MigratorTrait;

#[cfg(feature = "integration")]
mod area;
#[cfg(feature = "integration")]
mod area_factor;
#[cfg(feature = "integration")]
mod lifecycle;
#[cfg(feature = "integration")]
mod points;
#[cfg(feature = "integration")]
mod support;

#[test]
fn areas_migration_is_registered_first() {
    let names: Vec<String> = Migrator::migrations()
        .iter()
        .map(|migration| migration.name().to_owned())
        .collect();
    assert_eq!(names.first().map(String::as_str), Some("m0001_areas"));
}
