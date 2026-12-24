use super::presets::Preset;
use super::weights::Weights;

pub const CUSTOM_CHOICE: &str = "custom";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeightSetting {
    Preset(Preset),
    Custom(Weights),
}

impl WeightSetting {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Preset(preset) => preset.as_str(),
            Self::Custom(_) => CUSTOM_CHOICE,
        }
    }

    #[must_use]
    pub const fn weights(&self) -> Weights {
        match self {
            Self::Preset(preset) => preset.weights(),
            Self::Custom(weights) => *weights,
        }
    }
}

impl Default for WeightSetting {
    fn default() -> Self {
        Self::Preset(Preset::BestSelling)
    }
}
