use crate::{config, database, error::BootstrapError, loaders, seed_files};

pub async fn run() -> Result<(), BootstrapError> {
    let url = config::database_url()?;
    let seed = seed_files::read_seed(&config::seed_dir()).await?;
    let db = database::connect(&url, database::CONNECT_TIMEOUT).await?;
    loaders::run_all(&db, &seed).await?;
    tracing::info!("bootstrap finished");
    Ok(())
}
