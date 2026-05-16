use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use crate::db::drivers::DatabaseDriver;
use crate::db::drivers::postgres::PostgresDriver;
use crate::db::drivers::mysql::MySqlDriver;
use crate::db::drivers::sqlite::SqliteDriver;
use crate::db::types::*;
use crate::db::error::DbError;

type DynDriver = Box<dyn DatabaseDriver>;

pub struct ConnectionManager {
    connections: RwLock<HashMap<String, DynDriver>>,
    configs: RwLock<HashMap<String, ConnectionConfig>>,
    config_path: std::path::PathBuf,
}

impl ConnectionManager {
    pub fn new() -> Self {
        let config_dir = dirs::config_dir()
            .unwrap_or_else(|| std::path::PathBuf::from("."))
            .join("jbeaver");

        std::fs::create_dir_all(&config_dir).ok();

        ConnectionManager {
            connections: RwLock::new(HashMap::new()),
            configs: RwLock::new(HashMap::new()),
            config_path: config_dir.join("connections.json"),
        }
    }

    pub async fn connect(&self, config: ConnectionConfig) -> Result<(), DbError> {
        let name = config.name.clone();

        let driver: DynDriver = match config.kind {
            DbKind::Postgres => Box::new(PostgresDriver::connect(&config).await?),
            DbKind::MySQL => Box::new(MySqlDriver::connect(&config).await?),
            DbKind::SQLite => Box::new(SqliteDriver::connect(&config).await?),
        };

        let mut conns = self.connections.write().await;
        conns.insert(name.clone(), driver);

        // Save config
        let mut configs = self.configs.write().await;
        configs.insert(name, config);

        Ok(())
    }

    pub async fn test_connection(&self, config: &ConnectionConfig) -> Result<String, DbError> {
        let start = std::time::Instant::now();

        let driver: DynDriver = match config.kind {
            DbKind::Postgres => Box::new(PostgresDriver::connect(config).await?),
            DbKind::MySQL => Box::new(MySqlDriver::connect(config).await?),
            DbKind::SQLite => Box::new(SqliteDriver::connect(config).await?),
        };

        driver.ping().await?;
        let elapsed = start.elapsed().as_millis();

        Ok(format!("Connected successfully in {}ms", elapsed))
    }

    pub async fn disconnect(&self, name: &str) -> Result<(), DbError> {
        let mut conns = self.connections.write().await;
        if let Some(driver) = conns.remove(name) {
            driver.close().await;
            Ok(())
        } else {
            Err(DbError::ConnectionNotFound(name.to_string()))
        }
    }

    pub async fn get_connection(&self, name: &str) -> Result<tokio::sync::RwLockReadGuard<'_, HashMap<String, DynDriver>>, DbError> {
        let conns = self.connections.read().await;
        if conns.contains_key(name) {
            Ok(conns)
        } else {
            Err(DbError::ConnectionNotFound(name.to_string()))
        }
    }

    pub async fn execute_query(
        &self,
        conn_name: &str,
        sql: &str,
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> Result<QueryResult, DbError> {
        let conns = self.connections.read().await;
        let driver = conns.get(conn_name)
            .ok_or_else(|| DbError::ConnectionNotFound(conn_name.to_string()))?;

        driver.query(sql, limit, offset).await
    }

    pub async fn get_schema_tree(&self, conn_name: &str) -> Result<Vec<DatabaseNode>, DbError> {
        let conns = self.connections.read().await;
        let driver = conns.get(conn_name)
            .ok_or_else(|| DbError::ConnectionNotFound(conn_name.to_string()))?;

        driver.get_schema_tree().await
    }

    pub async fn get_table_columns(
        &self,
        conn_name: &str,
        schema: &str,
        table: &str,
    ) -> Result<Vec<ColumnInfo>, DbError> {
        let conns = self.connections.read().await;
        let driver = conns.get(conn_name)
            .ok_or_else(|| DbError::ConnectionNotFound(conn_name.to_string()))?;

        driver.get_table_columns(schema, table).await
    }

    pub async fn list_connections(&self) -> Vec<String> {
        let conns = self.connections.read().await;
        conns.keys().cloned().collect()
    }

    pub fn save_configs(&self, configs: &HashMap<String, ConnectionConfig>) -> Result<(), DbError> {
        let json = serde_json::to_string_pretty(configs)?;
        std::fs::write(&self.config_path, json)?;
        Ok(())
    }

    pub fn load_configs(&self) -> Result<HashMap<String, ConnectionConfig>, DbError> {
        if !self.config_path.exists() {
            return Ok(HashMap::new());
        }
        let json = std::fs::read_to_string(&self.config_path)?;
        let configs: HashMap<String, ConnectionConfig> = serde_json::from_str(&json)?;
        Ok(configs)
    }
}
