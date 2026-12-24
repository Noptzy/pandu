use pandu_application::assistant::AreaFact;
use pandu_application::assistant::area_fact::factor_label;
use pandu_domain::area::{FactorKey, Profile};
use pandu_testkit::FakeModel;
use pandu_testkit::assistant_world::assistant_world;

async fn facts() -> Vec<AreaFact> {
    let world = assistant_world(FakeModel::unconfigured());
    let board = world.queries().board(Profile::Coffee).await.unwrap();
    board.iter().map(AreaFact::of).collect()
}

#[tokio::test]
async fn the_board_and_the_detail_of_one_area_give_the_same_facts() {
    let world = assistant_world(FakeModel::unconfigured());
    let first = facts().await.remove(0);

    let detail = world
        .queries()
        .detail(first.id, Profile::Coffee)
        .await
        .unwrap();

    assert_eq!(AreaFact::from_detail(&detail), first);
}

#[tokio::test]
async fn factors_are_ranked_from_strongest_to_weakest() {
    for area in facts().await {
        let ranked = area.ranked_factors();

        assert!(ranked.windows(2).all(|pair| pair[0].1 >= pair[1].1));
        for key in FactorKey::ALL {
            assert!(ranked.contains(&(key, area.factor(key))));
        }
    }
}

#[tokio::test]
async fn counts_the_businesses_that_compete_with_the_chosen_profile() {
    let area = facts().await.remove(0);

    assert_eq!(area.businesses(Profile::Coffee), area.cafes);
    assert_eq!(area.businesses(Profile::Eatery), area.restaurants);
}

#[tokio::test]
async fn the_json_for_the_model_names_every_factor_in_indonesian() {
    let area = facts().await.remove(0);

    let json = area.to_json();

    assert_eq!(json["kecamatan"], area.name.as_str());
    assert_eq!(json["skor"], area.score);
    assert_eq!(json["peringkat_dari_30"], area.rank);
    for key in FactorKey::ALL {
        assert_eq!(
            json["faktor_0_sampai_100"][factor_label(key)],
            area.factor(key)
        );
    }
}
