use crate::support::{count, point, run, started};

#[tokio::test]
async fn food_points_check_category_range_and_natural_key() {
    let postgres = started().await;
    let connection = &postgres.admin;
    let food = |category: &str, name: &str, lon: f64, lat: f64| {
        point("fnb_point", "category", category, name, lon, lat)
    };
    run(connection, &food("cafe", "", 107.6, -6.9))
        .await
        .expect("empty name is allowed");
    assert!(
        run(connection, &food("cafe", "", 107.6, -6.9))
            .await
            .is_err()
    );
    run(connection, &food("snack", "", 107.6, -6.9))
        .await
        .expect("other category is allowed");
    assert!(
        run(connection, &food("bar", "X", 107.6, -6.9))
            .await
            .is_err()
    );
    assert!(
        run(connection, &food("cafe", "X", 180.1, -6.9))
            .await
            .is_err()
    );
    assert!(
        run(connection, &food("cafe", "X", 107.6, 90.1))
            .await
            .is_err()
    );
    assert_eq!(count(connection, "fnb_point").await, 2);
}

#[tokio::test]
async fn crowd_pullers_check_kind_range_and_natural_key() {
    let postgres = started().await;
    let connection = &postgres.admin;
    let puller = |kind: &str, name: &str, lon: f64, lat: f64| {
        point("crowd_puller", "kind", kind, name, lon, lat)
    };
    run(connection, &puller("mall", "M", 107.6, -6.9))
        .await
        .expect("mall inserts");
    assert!(
        run(connection, &puller("mall", "M", 107.6, -6.9))
            .await
            .is_err()
    );
    assert!(
        run(connection, &puller("park", "P", 107.6, -6.9))
            .await
            .is_err()
    );
    assert!(
        run(connection, &puller("mall", "M2", -180.5, -6.9))
            .await
            .is_err()
    );
    assert!(
        run(connection, &puller("mall", "M3", 107.6, -90.5))
            .await
            .is_err()
    );
    assert_eq!(count(connection, "crowd_puller").await, 1);
}
