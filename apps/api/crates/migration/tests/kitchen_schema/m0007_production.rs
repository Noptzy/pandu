use crate::support::{FIRST_BUSINESS, rows_in, run, two_businesses};

fn weights(preset: &str, values: &str) -> String {
    format!(
        "INSERT INTO production_weight (business_id, preset, jual, margin, tumbuh, putar, biaya, basi) VALUES ('{FIRST_BUSINESS}', '{preset}', {values})"
    )
}

fn plan(lines: &str) -> String {
    format!(
        "INSERT INTO production_plan (id, business_id, plan_date, lines, approved_at) VALUES (gen_random_uuid(), '{FIRST_BUSINESS}', '2026-12-17', '{lines}', now())"
    )
}

#[tokio::test]
async fn weights_must_be_known_non_negative_and_total_one_hundred() {
    let postgres = two_businesses().await;

    for sql in [
        weights("terlaris", "35, 15, 20, 15, 5, 9"),
        weights("custom", "101, -1, 0, 0, 0, 0"),
        weights("lain", "35, 15, 20, 15, 5, 10"),
    ] {
        assert!(run(&postgres, &sql).await.is_err(), "{sql}");
    }
    run(&postgres, &weights("custom", "100, 0, 0, 0, 0, 0"))
        .await
        .expect("one criterion may carry everything");
    assert!(
        run(&postgres, &weights("terlaris", "35, 15, 20, 15, 5, 10"))
            .await
            .is_err(),
        "one setting per business"
    );
}

#[tokio::test]
async fn plan_lines_must_be_a_list_and_leave_with_the_business() {
    let postgres = two_businesses().await;
    assert!(run(&postgres, &plan("{}")).await.is_err());
    run(&postgres, &plan("[]")).await.expect("plan");
    run(&postgres, &weights("modal", "15, 15, 10, 25, 15, 20"))
        .await
        .expect("weights");

    run(
        &postgres,
        &format!("DELETE FROM business WHERE id = '{FIRST_BUSINESS}'"),
    )
    .await
    .expect("delete");

    assert_eq!(rows_in(&postgres, "production_plan").await, 0);
    assert_eq!(rows_in(&postgres, "production_weight").await, 0);
}
