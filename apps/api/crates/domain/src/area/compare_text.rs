use super::compare::FactorReading;
use super::factors::FactorKey;

const fn phrase(key: FactorKey) -> &'static str {
    match key {
        FactorKey::Demand => "permintaan",
        FactorKey::Fit => "kecocokan pelanggan",
        FactorKey::Purchasing => "daya beli",
        FactorKey::Competition => "persaingan",
        FactorKey::Access => "akses",
        FactorKey::Attractors => "penarik keramaian",
    }
}

#[must_use]
pub fn summary_sentence(
    winner: &str,
    score: u8,
    strongest: FactorReading,
    weakest: FactorReading,
) -> String {
    format!(
        "{winner} unggul dengan skor {score}. Paling kuat di {} ({}), paling lemah di {} ({}).",
        phrase(strongest.key),
        strongest.value,
        phrase(weakest.key),
        weakest.value,
    )
}
