pub const CRITERIA_COUNT: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CriterionKind {
    Benefit,
    Cost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Criterion {
    AverageSales,
    Margin,
    Growth,
    StockTurnover,
    ProductionCost,
    SpoilageRisk,
}

impl Criterion {
    pub const ALL: [Self; CRITERIA_COUNT] = [
        Self::AverageSales,
        Self::Margin,
        Self::Growth,
        Self::StockTurnover,
        Self::ProductionCost,
        Self::SpoilageRisk,
    ];

    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::AverageSales => "jual",
            Self::Margin => "margin",
            Self::Growth => "tumbuh",
            Self::StockTurnover => "putar",
            Self::ProductionCost => "biaya",
            Self::SpoilageRisk => "basi",
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::AverageSales => "Rata-rata penjualan",
            Self::Margin => "Margin per porsi",
            Self::Growth => "Pertumbuhan penjualan",
            Self::StockTurnover => "Perputaran stok",
            Self::ProductionCost => "Biaya produksi per porsi",
            Self::SpoilageRisk => "Risiko basi atau tidak terjual",
        }
    }

    #[must_use]
    pub const fn kind(self) -> CriterionKind {
        match self {
            Self::AverageSales | Self::Margin | Self::Growth | Self::StockTurnover => {
                CriterionKind::Benefit
            }
            Self::ProductionCost | Self::SpoilageRisk => CriterionKind::Cost,
        }
    }

    #[must_use]
    pub const fn index(self) -> usize {
        self as usize
    }
}
