use pandu_bootstrap::seed_files::read_seed;
use pandu_bootstrap::seed_model::SeedData;

use super::paths::real_seed_dir;

pub async fn real_seed() -> SeedData {
    read_seed(&real_seed_dir()).await.expect("real seed loads")
}
