use testcontainers_modules::{
    testcontainers::{ContainerAsync, runners::AsyncRunner},
    valkey::{VALKEY_PORT, Valkey},
};

use crate::error::TestkitError;

pub struct TestValkey {
    pub url: String,
    pub host: String,
    pub port: u16,
    container: ContainerAsync<Valkey>,
}

impl TestValkey {
    pub async fn stop(&self) -> Result<(), TestkitError> {
        self.container.stop().await?;
        Ok(())
    }

    pub async fn pause(&self) -> Result<(), TestkitError> {
        self.container.pause().await?;
        Ok(())
    }

    pub async fn unpause(&self) -> Result<(), TestkitError> {
        self.container.unpause().await?;
        Ok(())
    }
}

pub async fn start_valkey() -> Result<TestValkey, TestkitError> {
    let container = Valkey::default().start().await?;
    let host = container.get_host().await?.to_string();
    let port = container.get_host_port_ipv4(VALKEY_PORT).await?;
    Ok(TestValkey {
        url: format!("redis://{host}:{port}"),
        host,
        port,
        container,
    })
}
