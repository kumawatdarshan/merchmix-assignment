use fred::prelude::*;
use std::time::Duration;

/// Thin wrapper around a fred client.
///
/// Cache failures are never fatal: they are logged and treated as misses so
/// the API keeps working when Redis is unavailable.
#[derive(Clone)]
pub struct Cache {
    client: Client,
}

impl Cache {
    pub async fn connect(redis_url: &str) -> Result<Self, String> {
        let config = Config::from_url(redis_url).map_err(|error| error.to_string())?;

        let client = Builder::from_config(config)
            .with_connection_config(|config| {
                config.connection_timeout = Duration::from_secs(1);
            })
            .build()
            .map_err(|error| error.to_string())?;

        // `init` keeps retrying while Redis is unreachable; bound it so the
        // API can fall back to SQLite instead of hanging at startup.
        tokio::time::timeout(Duration::from_secs(2), client.init())
            .await
            .map_err(|_| "timed out connecting to redis".to_string())?
            .map_err(|error| error.to_string())?;

        Ok(Self { client })
    }

    pub async fn get(&self, key: &str) -> Option<String> {
        match self.client.get::<Option<String>, _>(key).await {
            Ok(value) => value,
            Err(error) => {
                tracing::warn!(key, error = %error, "redis GET failed");
                None
            }
        }
    }

    pub async fn set_ex(&self, key: &str, value: &str, ttl_seconds: u64) {
        if let Err(error) = self
            .client
            .set::<(), _, _>(
                key,
                value,
                Some(Expiration::EX(ttl_seconds as i64)),
                None,
                false,
            )
            .await
        {
            tracing::warn!(key, error = %error, "redis SET failed");
        }
    }

    pub async fn del(&self, key: &str) {
        if let Err(error) = self.client.del::<i64, _>(key).await {
            tracing::warn!(key, error = %error, "redis DEL failed");
        }
    }

    pub async fn ping(&self) -> bool {
        matches!(
            tokio::time::timeout(Duration::from_secs(1), self.client.ping::<String>(None)).await,
            Ok(Ok(_))
        )
    }
}
