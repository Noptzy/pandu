use pandu_application::production::{ProductionError, SetWeightsUseCase, WeightsInput};
use pandu_domain::production::{Criterion, Preset, WeightError, WeightSetting, Weights};
use pandu_testkit::kitchen_world::{KitchenPorts, kitchen_owner};

fn values(numbers: [i64; 6]) -> [Option<i64>; 6] {
    numbers.map(Some)
}

async fn set(
    ports: &KitchenPorts,
    preset: Option<&str>,
    weights: Option<[Option<i64>; 6]>,
) -> Result<WeightSetting, ProductionError> {
    SetWeightsUseCase::new(ports.production.clone(), ports.clock.clone())
        .execute(
            &kitchen_owner(1),
            WeightsInput {
                preset: preset.map(str::to_owned),
                weights,
            },
        )
        .await
}

#[tokio::test]
async fn a_preset_or_a_full_set_of_own_weights_is_saved() {
    let ports = KitchenPorts::default();
    let business = kitchen_owner(1).business_id;
    let own = WeightSetting::Custom(Weights::new([100, 0, 0, 0, 0, 0]).unwrap());

    let preset = set(&ports, Some("modal"), None).await;
    assert_eq!(preset, Ok(WeightSetting::Preset(Preset::CapitalEfficiency)));
    for choice in [None, Some("custom")] {
        let custom = set(&ports, choice, Some(values([100, 0, 0, 0, 0, 0]))).await;

        assert_eq!(custom, Ok(own));
    }
    assert_eq!(ports.production.saved_weights(business), Some(own));
}

#[tokio::test]
async fn ambiguous_or_broken_choices_save_nothing() {
    let ports = KitchenPorts::default();
    let full = values([35, 15, 20, 15, 5, 10]);
    let mut partial = full;
    partial[2] = None;

    for (preset, weights, expected) in [
        (None, None, ProductionError::Selection),
        (Some("custom"), None, ProductionError::Selection),
        (Some("untung"), Some(full), ProductionError::Selection),
        (Some("laris"), None, ProductionError::UnknownPreset),
        (
            None,
            Some(partial),
            ProductionError::MissingWeight(Criterion::Growth),
        ),
        (
            None,
            Some(values([35, 15, 20, 15, 5, 9])),
            ProductionError::InvalidWeights(WeightError::TotalNotOneHundred { total: 99 }),
        ),
        (
            None,
            Some(values([101, -1, 0, 0, 0, 0])),
            ProductionError::InvalidWeights(WeightError::OutOfRange {
                criterion: Criterion::AverageSales,
                value: 101,
            }),
        ),
    ] {
        assert_eq!(set(&ports, preset, weights).await, Err(expected));
    }
    assert_eq!(
        ports.production.saved_weights(kitchen_owner(1).business_id),
        None
    );
}
