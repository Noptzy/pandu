#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FnbCategory {
    Cafe,
    Restaurant,
    Snack,
}

impl FnbCategory {
    pub const ALL: [Self; 3] = [Self::Cafe, Self::Restaurant, Self::Snack];

    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Cafe => "cafe",
            Self::Restaurant => "restaurant",
            Self::Snack => "snack",
        }
    }

    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|category| category.code() == code)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CrowdPullerKind {
    Campus,
    Office,
    Mall,
    School,
}

impl CrowdPullerKind {
    pub const ALL: [Self; 4] = [Self::Campus, Self::Office, Self::Mall, Self::School];

    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Campus => "campus",
            Self::Office => "office",
            Self::Mall => "mall",
            Self::School => "school",
        }
    }

    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.code() == code)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FnbPoint {
    pub category: FnbCategory,
    pub name: String,
    pub lon: f64,
    pub lat: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CrowdPuller {
    pub kind: CrowdPullerKind,
    pub name: String,
    pub lon: f64,
    pub lat: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MapPoints {
    pub fnb_points: Vec<FnbPoint>,
    pub crowd_pullers: Vec<CrowdPuller>,
}
