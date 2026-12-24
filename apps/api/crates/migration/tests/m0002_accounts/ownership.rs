use crate::support::{count, started};

const OWNED_TABLES: &str = "
WITH RECURSIVE owned (oid) AS (
    SELECT oid FROM pg_class
    WHERE relname IN ('user', 'business') AND relnamespace = 'public'::regnamespace
    UNION
    SELECT link.conrelid FROM pg_constraint AS link
    JOIN owned ON link.confrelid = owned.oid
    WHERE link.contype = 'f'
)";

#[tokio::test]
async fn every_link_to_an_owned_row_is_deleted_along_with_it() {
    let postgres = started().await;
    let links = format!(
        "{OWNED_TABLES} SELECT count(*) AS value FROM pg_constraint WHERE contype = 'f' AND confrelid IN (SELECT oid FROM owned)"
    );
    let surviving = format!("{links} AND confdeltype <> 'c'");

    assert!(count(&postgres, &links).await >= 3);
    assert_eq!(count(&postgres, &surviving).await, 0);
}

#[tokio::test]
async fn no_owner_column_is_left_without_a_foreign_key() {
    let postgres = started().await;
    let loose = "
        SELECT count(*) AS value FROM pg_attribute AS field
        JOIN pg_class AS relation ON relation.oid = field.attrelid
        WHERE relation.relnamespace = 'public'::regnamespace
          AND relation.relkind = 'r'
          AND NOT field.attisdropped
          AND field.attname IN ('user_id', 'business_id', 'owner_id')
          AND NOT EXISTS (
              SELECT 1 FROM pg_constraint AS link
              WHERE link.contype = 'f'
                AND link.conrelid = relation.oid
                AND field.attnum = ANY (link.conkey)
          )";

    assert_eq!(count(&postgres, loose).await, 0);
}
