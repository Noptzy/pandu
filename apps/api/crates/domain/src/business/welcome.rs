use std::collections::BTreeSet;
use std::str::FromStr;

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{kind} {value:?} tidak dikenal")]
pub struct UnknownWelcomeOption {
    pub kind: &'static str,
    pub value: String,
}

macro_rules! welcome_options {
    ($name:ident, $kind:literal, { $($variant:ident => $key:literal),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $name {
            $($variant),+
        }

        impl $name {
            pub const ALL: &[Self] = &[$(Self::$variant),+];

            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $key),+
                }
            }
        }

        impl FromStr for $name {
            type Err = UnknownWelcomeOption;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                Self::ALL
                    .iter()
                    .copied()
                    .find(|option| option.as_str() == value)
                    .ok_or_else(|| UnknownWelcomeOption {
                        kind: $kind,
                        value: value.to_owned(),
                    })
            }
        }
    };
}

welcome_options!(BusinessStage, "tahap usaha", {
    Planning => "baru",
    Operating => "jalan",
    Expanding => "cabang",
});

welcome_options!(FnbType, "jenis usaha", {
    CoffeeShop => "kopi",
    Eatery => "makan",
    TrendyDrinks => "minuman",
    Bakery => "roti",
    Snacks => "camilan",
    OnlineKitchen => "online",
});

welcome_options!(CustomerSegment, "pelanggan", {
    Students => "mahasiswa",
    OfficeWorkers => "pekerja_kantor",
    Families => "keluarga",
    Tourists => "wisatawan",
});

welcome_options!(PriceRange, "kisaran harga", {
    Budget => "ekonomis",
    Mid => "menengah",
    Premium => "premium",
});

impl BusinessStage {
    #[must_use]
    pub const fn needs_current_area(self) -> bool {
        !matches!(self, Self::Planning)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WelcomeProfile {
    pub stage: Option<BusinessStage>,
    pub current_area: Option<u16>,
    pub fnb_type: Option<FnbType>,
    pub customers: Option<BTreeSet<CustomerSegment>>,
    pub price_range: Option<PriceRange>,
}

impl WelcomeProfile {
    #[must_use]
    pub const fn is_complete(&self) -> bool {
        let Some(stage) = self.stage else {
            return false;
        };
        self.current_area.is_some() == stage.needs_current_area()
            && self.fnb_type.is_some()
            && self.customers.is_some()
            && self.price_range.is_some()
    }
}
