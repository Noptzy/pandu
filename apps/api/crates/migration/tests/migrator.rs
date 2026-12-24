use pandu_migration::Migrator;
use sea_orm_migration::MigratorTrait;

#[test]
fn migration_names_are_unique_and_in_ascending_order() {
    let names: Vec<String> = Migrator::migrations()
        .iter()
        .map(|migration| migration.name().to_owned())
        .collect();
    let mut expected = names.clone();
    expected.sort();
    expected.dedup();
    assert_eq!(names, expected);
}

#[test]
fn migration_names_are_not_blank() {
    for migration in Migrator::migrations() {
        assert_ne!(migration.name().trim(), "");
    }
}
