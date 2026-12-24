use std::str::FromStr;

use chrono::NaiveDate;
use thiserror::Error;
use uuid::Uuid;

use crate::area::Profile;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActionKind {
    SaveWatchlist,
    SaveProductionPlan,
    DeleteDuplicateSales,
}

impl ActionKind {
    pub const ALL: [Self; 3] = [
        Self::SaveWatchlist,
        Self::SaveProductionPlan,
        Self::DeleteDuplicateSales,
    ];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SaveWatchlist => "save_watchlist",
            Self::SaveProductionPlan => "save_production_plan",
            Self::DeleteDuplicateSales => "delete_duplicate_sales",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("jenis aksi {0:?} tidak dikenal")]
pub struct UnknownActionKind(pub String);

impl FromStr for ActionKind {
    type Err = UnknownActionKind;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.as_str() == value)
            .ok_or_else(|| UnknownActionKind(value.to_owned()))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProductionLine {
    pub menu_item_id: Uuid,
    pub quantity: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApprovalAction {
    SaveWatchlist {
        area_id: u32,
        profile: Profile,
    },
    SaveProductionPlan {
        plan_date: NaiveDate,
        lines: Vec<ProductionLine>,
    },
    DeleteDuplicateSales {
        sale_ids: Vec<Uuid>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ActionError {
    #[error("rencana produksi tidak punya satu pun menu")]
    EmptyPlan,
    #[error("jumlah produksi tiap menu harus lebih dari nol")]
    ZeroQuantity,
    #[error("tidak ada penjualan yang dipilih untuk dihapus")]
    NoSalesSelected,
}

impl ApprovalAction {
    #[must_use]
    pub const fn kind(&self) -> ActionKind {
        match self {
            Self::SaveWatchlist { .. } => ActionKind::SaveWatchlist,
            Self::SaveProductionPlan { .. } => ActionKind::SaveProductionPlan,
            Self::DeleteDuplicateSales { .. } => ActionKind::DeleteDuplicateSales,
        }
    }

    pub fn validate(&self) -> Result<(), ActionError> {
        match self {
            Self::SaveProductionPlan { lines, .. } if lines.is_empty() => {
                Err(ActionError::EmptyPlan)
            }
            Self::SaveProductionPlan { lines, .. }
                if lines.iter().any(|line| line.quantity == 0) =>
            {
                Err(ActionError::ZeroQuantity)
            }
            Self::DeleteDuplicateSales { sale_ids } if sale_ids.is_empty() => {
                Err(ActionError::NoSalesSelected)
            }
            Self::SaveWatchlist { .. }
            | Self::SaveProductionPlan { .. }
            | Self::DeleteDuplicateSales { .. } => Ok(()),
        }
    }
}
