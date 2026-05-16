use async_trait::async_trait;
use crate::db::types::*;
use crate::db::error::DbError;

#[async_trait]
pub trait DatabaseDriver: Send + Sync {
    async fn connect(config: &ConnectionConfig) -> Result<Self, DbError>
    where
        Self: Sized;

    async fn ping(&self) -> Result<(), DbError>;

    async fn query(&self, sql: &str, limit: Option<usize>, offset: Option<usize>) -> Result<QueryResult, DbError>;

    async fn get_databases(&self) -> Result<Vec<String>, DbError>;

    async fn get_schemas(&self, database: Option<&str>) -> Result<Vec<String>, DbError>;

    async fn get_tables(&self, schema: &str) -> Result<Vec<(String, String)>, DbError>; // (name, type)

    async fn get_table_columns(&self, schema: &str, table: &str) -> Result<Vec<ColumnInfo>, DbError>;

    async fn get_table_indexes(&self, schema: &str, table: &str) -> Result<Vec<IndexInfo>, DbError>;

    async fn get_foreign_keys(&self, schema: &str, table: &str) -> Result<Vec<ForeignKeyInfo>, DbError>;

    async fn get_schema_tree(&self) -> Result<Vec<DatabaseNode>, DbError>;

    async fn close(self);
}
