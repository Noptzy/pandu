use crate::area::Profile;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapMode {
    Coffee,
    Eatery,
    Density,
}

impl MapMode {
    pub const ALL: [Self; 3] = [Self::Coffee, Self::Eatery, Self::Density];

    #[must_use]
    pub const fn for_profile(profile: Profile) -> Self {
        match profile {
            Profile::Coffee => Self::Coffee,
            Profile::Eatery => Self::Eatery,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Coffee => "kopi",
            Self::Eatery => "makan",
            Self::Density => "kepadatan",
        }
    }

    #[must_use]
    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.as_str() == code)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MapEffect {
    pub mode: Option<MapMode>,
    pub select: Option<i16>,
    pub compare: Vec<i16>,
}

impl MapEffect {
    #[must_use]
    pub const fn points_at_areas(&self) -> bool {
        self.select.is_some() || !self.compare.is_empty()
    }

    #[must_use]
    pub fn after(self, earlier: Option<Self>) -> Self {
        match earlier {
            Some(kept) if kept.points_at_areas() && !self.points_at_areas() => kept,
            _ => self,
        }
    }
}
