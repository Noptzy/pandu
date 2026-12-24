use crate::error::BootstrapError;
use crate::seed_model::{AREA_FACTS_FILE, FactorUnits, ProfileSeed, factor_units};
use crate::seed_raw::{Factors, ProfileFacts};

pub fn profile_seed(
    profile: &'static str,
    facts: ProfileFacts,
    place: &str,
) -> Result<ProfileSeed, BootstrapError> {
    let place = format!("{place} {profile}");
    let competitors = non_negative(&place, "competitors", facts.competitors)?;
    let competitors_certain =
        non_negative(&place, "competitors_certain", facts.competitors_certain)?;
    if competitors_certain > competitors {
        return Err(invalid(
            &place,
            "competitors_certain",
            "exceeds competitors",
        ));
    }
    if facts.confidence.trim().is_empty() {
        return Err(invalid(&place, "confidence", "is blank"));
    }
    Ok(ProfileSeed {
        profile,
        factors: factor_set(&facts.factors, &place)?,
        potential_customers: non_negative(
            &place,
            "potential_customers",
            facts.potential_customers,
        )?,
        confidence: facts.confidence,
        competitors,
        competitors_certain,
        reasons: facts.reasons,
        risks: facts.risks,
    })
}

pub fn non_negative(place: &str, field: &str, value: i32) -> Result<i32, BootstrapError> {
    if value < 0 {
        return Err(invalid(place, field, "must not be negative"));
    }
    Ok(value)
}

#[must_use]
pub fn invalid(place: &str, field: &str, problem: &str) -> BootstrapError {
    BootstrapError::seed(AREA_FACTS_FILE, format!("{place}: {field} {problem}"))
}

fn factor_set(factors: &Factors, place: &str) -> Result<FactorUnits, BootstrapError> {
    let units = |name: &str, value: f64| {
        factor_units(value).ok_or_else(|| {
            invalid(
                place,
                &format!("factors.{name}"),
                &format!("{value} is outside 0 to 100"),
            )
        })
    };
    Ok(FactorUnits {
        d: units("D", factors.d)?,
        f: units("F", factors.f)?,
        p: units("P", factors.p)?,
        k: units("K", factors.k)?,
        a: units("A", factors.a)?,
        g: units("G", factors.g)?,
    })
}
