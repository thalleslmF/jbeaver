use async_trait::async_trait;
use rusqlite::Connection;
use std::sync::Mutex;
use crate::db::drivers::DatabaseDriver;
use crate::db::types::*;
use crate::db::error::DbError;

pub struct SqliteDriver {
    conn: Mutex<Connection>,
}

#[async_trait]
impl DatabaseDriver for SqliteDriver {
    async fn connect(config: &ConnectionConfig) -> Result<Self, DbError> {
        let path = config.file_path.as_deref().unwrap_or(":memory:");
        let conn = Connection::open(path)?;

        // Enable WAL for better concurrent read performance
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;

        Ok(SqliteDriver { conn: Mutex::new(conn) })
    }

    async fn ping(&self) -> Result<(), DbError> {
        let conn = self.conn.lock().unwrap();
        conn.execute_batch("SELECT 1")?;
        Ok(())
    }

    async fn query(&self, sql: &str, limit: Option<usize>, offset: Option<usize>) -> Result<QueryResult, DbError> {
        let start = std::time::Instant::now();
        let conn = self.conn.lock().unwrap();

        let limited_sql = if let Some(l) = limit {
            let off = offset.unwrap_or(0);
            format!("{} LIMIT {} OFFSET {}", sql.trim().trim_end_matches(';'), l, off)
        } else {
            sql.to_string()
        };

        let mut stmt = conn.prepare(&limited_sql)?;
        let col_count = stmt.column_count();
        let columns: Vec<ColumnMeta> = (0..col_count)
            .map(|i| ColumnMeta {
                name: stmt.column_name(i).unwrap_or("?").to_string(),
                data_type: stmt.column_type(i).map(|t| format!("{:?}", t)).unwrap_or_default(),
                nullable: true,
                is_pk: false,
                default: None,
            })
            .collect();

        let rows: Vec<Vec<serde_json::Value>> = stmt
            .query_map([], |row| {
                let mut values = Vec::new();
                for i in 0..col_count {
                    let val: rusqlite::Result<serde_json::Value> = row.get(i);
                    values.push(val.unwrap_or(serde_json::Value::Null));
                }
                Ok(values)
            })?
            .filter_map(|r| r.ok())
            .collect();

        let duration = start.elapsed().as_millis() as u64;

        Ok(QueryResult {
            columns,
            row_count: rows.len(),
            rows,
            duration_ms: duration,
            truncated: limit.map(|l| rows.len() >= l).unwrap_or(false),
        })
    }

    async fn get_databases(&self) -> Result<Vec<String>, DbError> {
        // SQLite is single-file, return the database name
        Ok(vec!["main".to_string()])
    }

    async fn get_schemas(&self, _database: Option<&str>) -> Result<Vec<String>, DbError> {
        Ok(vec!["main".to_string()])
    }

    async fn get_tables(&self, schema: &str) -> Result<Vec<(String, String)>, DbError> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT name, type FROM sqlite_master WHERE type IN ('table', 'view') AND name NOT LIKE 'sqlite_%' ORDER BY name"
        )?;

        let results = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?
            .filter_map(|r| r.ok())
            .collect();

        Ok(results)
    }

    async fn get_table_columns(&self, _schema: &str, table: &str) -> Result<Vec<ColumnInfo>, DbError> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(&format!("PRAGMA table_info('{}')", table))?;

        let results = stmt
            .query_map([], |row| {
                Ok(ColumnInfo {
                    name: row.get::<_, String>(1)?,
                    data_type: row.get::<_, String>(2)?,
                    nullable: !row.get::<_, bool>(3)?,
                    is_pk: row.get::<_, bool>(5)?,
                    is_auto_increment: false,
                    default: row.get::<_, Option<String>>(4)?,
                    comment: None,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();

        Ok(results)
    }

    async fn get_table_indexes(&self, _schema: &str, table: &str) -> Result<Vec<IndexInfo>, DbError> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(&format!("PRAGMA index_list('{}')", table))?;

        let indexes: Vec<(String, bool)> = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(1)?, row.get::<_, bool>(2)?))
            })?
            .filter_map(|r| r.ok())
            .collect();

        let mut result = Vec::new();
        for (name, unique) in indexes {
            let is_primary = name.starts_with("sqlite_autoindex") && name.contains("primary");
            let mut idx_stmt = conn.prepare(&format!("PRAGMA index_info('{}')", name))?;
            let columns: Vec<String> = idx_stmt
                .query_map([], |row| row.get::<_, String>(2))?
                .filter_map(|r| r.ok())
                .collect();

            result.push(IndexInfo { name, columns, unique: !unique, primary: is_primary });
        }

        Ok(result)
    }

    async fn get_foreign_keys(&self, _schema: &str, table: &str) -> Result<Vec<ForeignKeyInfo>, DbError> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(&format!("PRAGMA foreign_key_list('{}')", table))?;

        let results = stmt
            .query_map([], |row| {
                Ok(ForeignKeyInfo {
                    constraint_name: format!("fk_{}_{}", table, row.get::<_, usize>(0)?),
                    column_name: row.get::<_, String>(3)?,
                    referenced_schema: "main".to_string(),
                    referenced_table: row.get::<_, String>(2)?,
                    referenced_column: row.get::<_, String>(4)?,
                    on_delete: row.get::<_, Option<String>>(5)?,
                    on_update: row.get::<_, Option<String>>(6)?,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();

        Ok(results)
    }

    async fn get_schema_tree(&self) -> Result<Vec<DatabaseNode>, DbError> {
        let tables = self.get_tables("main").await?;
        let table_nodes: Vec<DatabaseNode> = tables
            .into_iter()
            .map(|(name, table_type)| DatabaseNode {
                name,
                kind: if table_type == "view" { NodeKind::View } else { NodeKind::Table },
                children: vec![],
            })
            .collect();

        Ok(vec![DatabaseNode {
            name: "main".to_string(),
            kind: NodeKind::Database,
            children: vec![DatabaseNode {
                name: "main".to_string(),
                kind: NodeKind::Schema,
                children: table_nodes,
            }],
        }])
    }

    async fn close(self) {
        // Connection drops automatically
    }
}
