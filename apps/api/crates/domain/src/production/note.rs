#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProductionNote {
    NoSalesYet,
    StockStillEnough,
    StockOutlastsShelfLife {
        stock: u32,
        cover_tenths: u128,
        shelf_life_days: u32,
    },
}

impl ProductionNote {
    #[must_use]
    pub fn text(&self) -> String {
        match self {
            Self::NoSalesYet => "Belum ada data penjualan".to_owned(),
            Self::StockStillEnough => "Stok masih cukup".to_owned(),
            Self::StockOutlastsShelfLife {
                stock,
                cover_tenths,
                shelf_life_days,
            } => format!(
                "Stok {stock} cukup {},{} hari, masa simpan {shelf_life_days} hari",
                cover_tenths / 10,
                cover_tenths % 10
            ),
        }
    }
}
