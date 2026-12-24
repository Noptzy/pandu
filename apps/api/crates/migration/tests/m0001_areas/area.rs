use crate::support::{area, area_with, count, run, scalar, started};

const POLYGON: &str = "'{\"type\":\"Polygon\",\"coordinates\":[]}'";

#[tokio::test]
async fn stores_the_density_inputs_with_exact_types() {
    let postgres = started().await;
    let connection = &postgres.admin;
    run(
        connection,
        &area_with(1, "A", "79226, 6260000, 57, 137, 12", POLYGON),
    )
    .await
    .expect("area inserts");
    let types: String = scalar(
        connection,
        "SELECT string_agg(data_type, ',' ORDER BY column_name) FROM information_schema.columns \
         WHERE table_name = 'area' AND column_name IN ('population', 'area_m2', 'count_cafe', 'count_restaurant', 'count_snack')",
    )
    .await;
    assert_eq!(types, "bigint,integer,integer,integer,integer");
    let area_m2: i64 = scalar(connection, "SELECT area_m2 FROM area").await;
    assert_eq!(area_m2, 6_260_000);
}

#[tokio::test]
async fn rejects_a_negative_area_id() {
    let postgres = started().await;
    assert!(run(&postgres.admin, &area(-1, "A")).await.is_err());
}

#[tokio::test]
async fn rejects_a_blank_or_duplicate_name() {
    let postgres = started().await;
    let connection = &postgres.admin;
    assert!(run(connection, &area(1, " ")).await.is_err());
    run(connection, &area(1, "A")).await.expect("area inserts");
    assert!(run(connection, &area(2, "A")).await.is_err());
    assert_eq!(count(connection, "area").await, 1);
}

#[tokio::test]
async fn rejects_an_area_size_of_zero_or_less() {
    let postgres = started().await;
    let connection = &postgres.admin;
    assert!(
        run(connection, &area_with(1, "A", "10, 0, 1, 1, 1", POLYGON))
            .await
            .is_err()
    );
    assert!(
        run(connection, &area_with(1, "A", "10, -5, 1, 1, 1", POLYGON))
            .await
            .is_err()
    );
}

#[tokio::test]
async fn rejects_negative_population_and_counts() {
    let postgres = started().await;
    let connection = &postgres.admin;
    for numbers in [
        "-1, 1500000, 1, 1, 1",
        "10, 1500000, -1, 1, 1",
        "10, 1500000, 1, -1, 1",
        "10, 1500000, 1, 1, -1",
    ] {
        assert!(
            run(connection, &area_with(1, "A", numbers, POLYGON))
                .await
                .is_err(),
            "{numbers}"
        );
    }
}

#[tokio::test]
async fn accepts_zero_population_and_zero_counts() {
    let postgres = started().await;
    run(
        &postgres.admin,
        &area_with(1, "A", "0, 1, 0, 0, 0", POLYGON),
    )
    .await
    .expect("zeros are allowed");
}

#[tokio::test]
async fn rejects_missing_values_and_geometry_that_is_not_an_object() {
    let postgres = started().await;
    let connection = &postgres.admin;
    assert!(
        run(connection, "INSERT INTO area (id, name) VALUES (1, 'A')")
            .await
            .is_err()
    );
    assert!(
        run(
            connection,
            &area_with(1, "A", "10, 1500000, 1, 1, 1", "'[1]'")
        )
        .await
        .is_err()
    );
}
