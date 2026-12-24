use crate::support::{area, count, factor, run, started};

#[tokio::test]
async fn accepts_both_profiles_for_an_area() {
    let postgres = started().await;
    let connection = &postgres.admin;
    run(connection, &area(1, "A")).await.expect("area inserts");
    run(connection, &factor(1, "coffee", 1_000_000, 10, 10))
        .await
        .expect("coffee inserts");
    run(connection, &factor(1, "eatery", 0, 10, 0))
        .await
        .expect("eatery inserts");
    assert_eq!(count(connection, "area_factor").await, 2);
}

#[tokio::test]
async fn rejects_a_factor_outside_zero_to_one_million() {
    let postgres = started().await;
    let connection = &postgres.admin;
    run(connection, &area(1, "A")).await.expect("area inserts");
    assert!(
        run(connection, &factor(1, "coffee", 1_000_001, 10, 10))
            .await
            .is_err()
    );
    assert!(
        run(connection, &factor(1, "coffee", -1, 10, 10))
            .await
            .is_err()
    );
}

#[tokio::test]
async fn rejects_an_unknown_profile_and_a_missing_area() {
    let postgres = started().await;
    let connection = &postgres.admin;
    run(connection, &area(1, "A")).await.expect("area inserts");
    assert!(
        run(connection, &factor(1, "bakery", 5, 10, 10))
            .await
            .is_err()
    );
    assert!(
        run(connection, &factor(9, "coffee", 5, 10, 10))
            .await
            .is_err()
    );
}

#[tokio::test]
async fn rejects_certain_competitors_above_all_competitors() {
    let postgres = started().await;
    let connection = &postgres.admin;
    run(connection, &area(1, "A")).await.expect("area inserts");
    assert!(
        run(connection, &factor(1, "coffee", 5, 10, 11))
            .await
            .is_err()
    );
    assert!(
        run(connection, &factor(1, "coffee", 5, -1, -1))
            .await
            .is_err()
    );
}

#[tokio::test]
async fn rejects_a_second_row_for_the_same_area_and_profile() {
    let postgres = started().await;
    let connection = &postgres.admin;
    run(connection, &area(1, "A")).await.expect("area inserts");
    run(connection, &factor(1, "coffee", 5, 10, 10))
        .await
        .expect("first inserts");
    assert!(
        run(connection, &factor(1, "coffee", 6, 10, 10))
            .await
            .is_err()
    );
}

#[tokio::test]
async fn deleting_an_area_deletes_its_factors() {
    let postgres = started().await;
    let connection = &postgres.admin;
    run(connection, &area(1, "A")).await.expect("area inserts");
    run(connection, &factor(1, "coffee", 5, 10, 10))
        .await
        .expect("factor inserts");
    run(connection, "DELETE FROM area WHERE id = 1")
        .await
        .expect("area deletes");
    assert_eq!(count(connection, "area_factor").await, 0);
}
