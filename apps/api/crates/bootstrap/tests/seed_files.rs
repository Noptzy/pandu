#[path = "common/areas.rs"]
mod areas;
#[path = "common/paths.rs"]
mod paths;
#[path = "common/points.rs"]
mod points;
#[path = "common/profile.rs"]
mod profile;
#[path = "common/temp_dir.rs"]
mod temp_dir;

use pandu_bootstrap::seed_files::read_seed;
use temp_dir::TempDir;

fn write_valid_seed(dir: &TempDir) {
    dir.write("areas.geojson", &areas::area_shapes(30).to_string());
    dir.write("area-facts.json", &areas::area_facts(30).to_string());
    dir.write(
        "fnb-points.geojson",
        &points::points(5775, "category", "cafe").to_string(),
    );
    dir.write(
        "crowd-pullers.geojson",
        &points::points(2161, "kind", "school").to_string(),
    );
}

#[tokio::test]
async fn reads_the_real_seed_folder() {
    let seed = read_seed(&paths::real_seed_dir())
        .await
        .expect("real seed loads");
    assert_eq!(seed.areas.len(), 30);
    assert_eq!(seed.fnb_points.len(), 5775);
    assert_eq!(seed.crowd_pullers.len(), 2161);
}

#[tokio::test]
async fn real_seed_factors_fit_the_stored_range() {
    let seed = read_seed(&paths::real_seed_dir())
        .await
        .expect("real seed loads");
    for area in &seed.areas {
        for profile in &area.profiles {
            let factors = profile.factors;
            for units in [
                factors.d, factors.f, factors.p, factors.k, factors.a, factors.g,
            ] {
                assert!((0..=1_000_000).contains(&units));
            }
            assert!(profile.competitors_certain <= profile.competitors);
        }
    }
}

#[tokio::test]
async fn real_seed_texts_do_not_repeat_their_own_label() {
    let seed = read_seed(&paths::real_seed_dir())
        .await
        .expect("real seed loads");
    let profiles = seed.areas.iter().flat_map(|area| &area.profiles);
    for text in profiles.flat_map(|profile| profile.reasons.iter().chain(&profile.risks)) {
        let doubled = text.split_once(": ").is_some_and(|(label, rest)| {
            let subject = label.strip_suffix(" lemah").unwrap_or(label);
            rest.starts_with(subject)
        });
        assert!(!doubled, "{text}");
    }
}

#[tokio::test]
async fn reads_a_generated_seed_folder() {
    let dir = TempDir::new("valid");
    write_valid_seed(&dir);
    let seed = read_seed(dir.path()).await.expect("generated seed loads");
    assert_eq!(seed.areas.len(), 30);
    assert_eq!(seed.fnb_points[0].label, "cafe");
    assert_eq!(seed.crowd_pullers[0].label, "school");
}

#[tokio::test]
async fn a_missing_folder_names_the_first_file() {
    let dir = TempDir::new("missing-folder");
    let missing = dir.path().join("not-here");
    let error = read_seed(&missing).await.expect_err("missing folder fails");
    assert!(error.to_string().contains("areas.geojson"), "{error}");
}

#[tokio::test]
async fn a_missing_file_names_that_file() {
    let dir = TempDir::new("missing-file");
    write_valid_seed(&dir);
    std::fs::remove_file(dir.path().join("crowd-pullers.geojson")).expect("file removed");
    let error = read_seed(dir.path()).await.expect_err("missing file fails");
    assert!(
        error.to_string().contains("crowd-pullers.geojson"),
        "{error}"
    );
}

#[tokio::test]
async fn malformed_json_on_disk_names_the_file() {
    let dir = TempDir::new("malformed");
    write_valid_seed(&dir);
    dir.write(
        "fnb-points.geojson",
        "{\"type\": \"FeatureCollection\", \"features\": [",
    );
    let error = read_seed(dir.path())
        .await
        .expect_err("malformed json fails");
    assert!(error.to_string().contains("fnb-points.geojson"), "{error}");
}

#[tokio::test]
async fn an_empty_file_names_the_file() {
    let dir = TempDir::new("empty-file");
    write_valid_seed(&dir);
    dir.write("area-facts.json", "");
    let error = read_seed(dir.path()).await.expect_err("empty file fails");
    assert!(error.to_string().contains("area-facts.json"), "{error}");
}

#[tokio::test]
async fn a_wrong_count_on_disk_names_the_file() {
    let dir = TempDir::new("wrong-count");
    write_valid_seed(&dir);
    dir.write(
        "crowd-pullers.geojson",
        &points::points(2160, "kind", "mall").to_string(),
    );
    let error = read_seed(dir.path()).await.expect_err("wrong count fails");
    let text = error.to_string();
    assert!(
        text.contains("crowd-pullers.geojson") && text.contains("expected 2161"),
        "{text}"
    );
}
