use pandu_domain::area::Verdict;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum VerdictCode {
    VeryPromising,
    Promising,
    NeedsFieldCheck,
    NotPromising,
}

impl From<Verdict> for VerdictCode {
    fn from(verdict: Verdict) -> Self {
        match verdict {
            Verdict::VeryPromising => Self::VeryPromising,
            Verdict::Promising => Self::Promising,
            Verdict::NeedsFieldCheck => Self::NeedsFieldCheck,
            Verdict::NotPromising => Self::NotPromising,
        }
    }
}
