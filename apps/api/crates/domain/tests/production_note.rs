use pandu_domain::production::ProductionNote;

fn outlasts(stock: u32, cover_tenths: u128, shelf_life_days: u32) -> ProductionNote {
    ProductionNote::StockOutlastsShelfLife {
        stock,
        cover_tenths,
        shelf_life_days,
    }
}

#[test]
fn the_prototype_dimsum_text_is_reproduced_exactly() {
    assert_eq!(
        outlasts(46, 26, 2).text(),
        "Stok 46 cukup 2,6 hari, masa simpan 2 hari"
    );
}

#[test]
fn stock_still_enough_uses_the_prototype_text() {
    assert_eq!(ProductionNote::StockStillEnough.text(), "Stok masih cukup");
}

#[test]
fn no_sales_yet_has_its_own_text() {
    assert_eq!(
        ProductionNote::NoSalesYet.text(),
        "Belum ada data penjualan"
    );
}

#[test]
fn cover_days_always_show_one_decimal_with_a_comma() {
    assert_eq!(
        outlasts(10, 30, 1).text(),
        "Stok 10 cukup 3,0 hari, masa simpan 1 hari"
    );
    assert_eq!(
        outlasts(10, 5, 1).text(),
        "Stok 10 cukup 0,5 hari, masa simpan 1 hari"
    );
    assert_eq!(
        outlasts(10, 1234, 2).text(),
        "Stok 10 cukup 123,4 hari, masa simpan 2 hari"
    );
}

#[test]
fn the_largest_cover_does_not_overflow_the_text() {
    assert_eq!(
        outlasts(u32::MAX, u128::MAX, u32::MAX).text(),
        format!(
            "Stok 4294967295 cukup {},{} hari, masa simpan 4294967295 hari",
            u128::MAX / 10,
            u128::MAX % 10
        )
    );
}
