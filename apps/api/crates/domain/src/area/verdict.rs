use super::score::{AreaScore, POINT};

const VERY_PROMISING_FROM: u32 = 80 * POINT;
const PROMISING_FROM: u32 = 65 * POINT;
const NEEDS_FIELD_CHECK_FROM: u32 = 50 * POINT;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Verdict {
    VeryPromising,
    Promising,
    NeedsFieldCheck,
    NotPromising,
}

impl Verdict {
    #[must_use]
    pub const fn from_score(score: AreaScore) -> Self {
        match score.exact() {
            VERY_PROMISING_FROM.. => Self::VeryPromising,
            PROMISING_FROM.. => Self::Promising,
            NEEDS_FIELD_CHECK_FROM.. => Self::NeedsFieldCheck,
            _ => Self::NotPromising,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::VeryPromising => "Sangat potensial",
            Self::Promising => "Potensial",
            Self::NeedsFieldCheck => "Perlu cek lapangan",
            Self::NotPromising => "Kurang potensial",
        }
    }
}
