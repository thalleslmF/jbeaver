use async_trait::async_trait;
use sqlx::mysql::MySqlPoolOptions;
use crate::db::drivers::DatabaseDriver;
use crate::db::types::*;
use crate::db::error::DbError;

pub struct MySqlDriver {
    pool: sqlx::MySqlPool,
}

#[async_trait]
impl DatabaseDriver for MySqlDriver {
    async fn connect(config: &ConnectionConfig) -> Result<Self, DbError> {
        let host = config.host.as_deref().unwrap_or("localhost");
        let port = config.port.unwrap_or(3306);
        let database = config.database.as_deref().unwrap_or("mysql");
        let username = config.username.as_deref().unwrap_or("root");
        let password = config.password.as_deref().unwrap_or("");

        let conn_str = format!(
            "mysql://{}:{}@{}:{}/{}",
            username, password, host, port, database
        );

        let pool = MySqlPoolOptions::new()
            .max_connections(5)
            .connect(&conn_str)
            .await
            .map_err(|e| DbError::ConnectionFailed(e.to_string()))?;

        Ok(MySqlDriver { pool })
    }

    async fn ping(&self) -> Result<(), DbError> {
        sqlx::query("SELECT 1")
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn query(&self, sql: &str, limit: Option<usize>, offset: Option<usize>) -> Result<QueryResult, DbError> {
        let start = std::time::Instant::now();
        let limited_sql = if let Some(l) = limit {
            let off = offset.unwrap_or(0);
            format!("{} LIMIT {} OFFSET {}", sql.trim().trim_end_matches(';'), l, off)
        } else {
            sql.to_string()
        };

        let rows = sqlx::query(&limited_sql).fetch_all(&self.pool).await?;
        let duration = start.elapsed().as_millis() as u64;

        if rows.is_empty() {
            return Ok(QueryResult { columns: vec![], rows: vec![], row_count: 0, duration_ms: duration, truncated: false });
        }

        let columns: Vec<ColumnMeta> = rows[0]
            .columns()
            .iter()
            .map(|col| ColumnMeta {
                name: col.name().to_string(),
                data_type: col.type_info().to_string(),
                nullable: true,
                is_pk: false,
                default: None,
            })
            .collect();

        let result_rows: Vec<Vec<serde_json::Value>> = rows
            .iter()
            .map(|row| {
                (0..columns.len())
                    .map(|i| {
                        let val: Result<serde_json::Value, _> = row.try_get(i);
                        val.unwrap_or(serde_json::Value::Null)
                    })
                    .collect()
            })
            .collect();

        Ok(QueryResult {
            columns,
            rows: result_rows,
            row_count: result_rows.len(),
            duration_ms: duration,
            truncated: limit.map(|l| result_rows.len() >= l).unwrap_or(false),
        })
    }

    async fn get_databases(&self) -> Result<Vec<String>, DbError> {
        let rows: Vec<(String,)> = sqlx::query_as("SHOW DATABASES")
            .fetch_all(&self.pool)
            .await?;
        Ok(rows.into_iter().map(|r| r.0).collect())
    }

    async fn get_schemas(&self, database: Option<&str>) -> Result<Vec<String>, DbError> {
        // MySQL treats databases as schemas
        if let Some(db) = database {
            let rows: Vec<(String,)> = sqlx::query_as("SELECT SCHEMA_NAME FROM information_schema.schemata WHERE SCHEMA_NAME = ?")
                .bind(db)
                .fetch_all(&self.pool)
                .await?;
            Ok(rows.into_iter().map(|r| r.0).collect())
        } else {
            self.get_databases().await
        }
    }

    async fn get_tables(&self, schema: &str) -> Result<Vec<(String, String)>, DbError> {
        let rows: Vec<(String, String)> = sqlx::query_as(
            "SELECT TABLE_NAME, TABLE_TYPE FROM information_schema.tables \
             WHERE TABLE_SCHEMA = ? ORDER BY TABLE_NAME"
        )
        .bind(schema)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(|(name, ttype)| {
            (name, if ttype == "VIEW" { "VIEW".to_string() } else { "TABLE".to_string() })
        }).collect())
    }

    async fn get_table_columns(&self, schema: &str, table: &str) -> Result<Vec<ColumnInfo>, DbError> {
        let rows: Vec<(String, String, String, String, Option<String>, Option<String>)> = sqlx::query_as(
            "SELECT COLUMN_NAME, DATA_TYPE, IS_NULLABLE, \
                    COALESCE(CHARACTER_MAXIMUM_LENGTH, ''), \
                    COLUMN_DEFAULT, COLUMN_COMMENT \
             FROM information_schema.columns \
             WHERE TABLE_SCHEMA = ? AND TABLE_NAME = ? \
             ORDER BY ORDINAL_POSITION"
        )
        .bind(schema)
        .bind(table)
        .fetch_all(&self.pool)
        .await?;

        // Get PK columns
        let pk_rows: Vec<(String,)> = sqlx::query_as(
            "SELECT COLUMN_NAME FROM information_schema.key_column_usage kcu \
             JOIN information_schema.table_constraints tc USING (CONSTRAINT_NAME, TABLE_SCHEMA, TABLE_NAME) \
             WHERE tc.CONSTRAINT_TYPE = 'PRIMARY KEY' \
                AND kcu.TABLE_SCHEMA = ? AND kcu.TABLE_NAME = ?"
        )
        .bind(schema)
        .bind(table)
        .fetch_all(&self.pool)
        .await?;

        let pk_columns: Vec<String> = pk_rows.into_iter().map(|r| r.0).collect();

        Ok(rows.into_iter().map(|(name, data_type, nullable, _char_len, default, comment)| {
            ColumnInfo {
                name,
                data_type,
                nullable: nullable == "YES",
                is_pk: pk_columns.contains(&name),
                is_auto_increment: default.as_deref().map(|d| d.contains("auto_increment") || d.contains("AUTO_INCREMENT")).unwrap_or(false),
                default,
                comment,
            }
        }).collect())
    }

    async fn get_table_indexes(&self, schema: &str, table: &str) -> Result<Vec<IndexInfo>, DbError> {
        let rows: Vec<(String, String, bool, bool)> = sqlx::query_as(
            "SELECT INDEX_NAME, COLUMN_NAME, NON_UNIQUE, \
                    IF(INDEX_NAME = 'PRIMARY', TRUE, FALSE) \
             FROM information_schema.statistics \
             WHERE TABLE_SCHEMA = ? AND TABLE_NAME = ? \
             ORDER BY INDEX_NAME, SEQ_IN_INDEX"
        )
        .bind(schema)
        .bind(table)
        .fetch_all(&self.pool)
        .await?;

        let mut index_map: std::collections::HashMap<String, (Vec<String>, bool, bool)> = std::collections::HashMap::new();
        for (name, col, non_unique, is_primary) in rows {
            let entry = index_map.entry(name).or_insert_with(|| (vec![], !non_unique, is_primary));
            entry.0.push(col);
        }

        Ok(index_map.into_iter().map(|(name, (columns, unique, primary))| {
            IndexInfo { name, columns, unique, primary }
        }).collect())
    }

    async fn get_foreign_keys(&self, schema: &str, table: &str) -> Result<Vec<ForeignKeyInfo>, DbError> {
        let rows: Vec<(String, String, String, String, String, String, String)> = sqlx::query_as(
            "SELECT kcu.CONSTRAINT_NAME, kcu.COLUMN_NAME, \
                    kcu.REFERENCED_TABLE_SCHEMA, kcu.REFERENCED_TABLE_NAME, kcu.REFERENCED_COLUMN_NAME, \
                    rc.UPDATE_RULE, rc.DELETE_RULE \
             FROM information_schema.key_column_usage kcu \
             JOIN information_schema.referential_constraints rc ON \
                kcu.CONSTRAINT_NAME = rc.CONSTRAINT_NAME AND \
                kcu.TABLE_SCHEMA = rc.CONSTRAINT_SCHEMA \
             WHERE kcu.TABLE_SCHEMA = ? AND kcu.TABLE_NAME = ? AND kcu.REFERENCED_TABLE_NAME IS NOT NULL"
        )
        .bind(schema)
        .bind(table)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(|(name, col, ref_schema, ref_table, ref_col, update_rule, delete_rule)| {
            ForeignKeyInfo {
                constraint_name: name,
                column_name: col,
                referenced_schema: ref_schema,
                referenced_table: ref_table,
                referenced_column: ref_col,
                on_delete: Some(delete_rule),
                on_update: Some(update_rule),
            }
        }).collect())
    }

    async fn get_schema_tree(&self) -> Result<Vec<DatabaseNode>, DbError> {
        let databases = self.get_databases().await?;
        let mut root = Vec::new();

        for db_name in databases {
            let tables = self.get_tables(&db_name).await?;
            let table_nodes: Vec<DatabaseNode> = tables.into_iter().map(|(name, table_type)| {
                DatabaseNode {
                    name,
                    kind: if table_type == "VIEW" { NodeKind::View } else { NodeKind::Table },
                    children: vec![],
                }
            }).collect();

            root.push(DatabaseNode {
                name: db_name,
                kind: NodeKind::Database,
                children: vec![DatabaseNode {
                    name: "public".to_string(),
                    kind: NodeKind::Schema,
                    children: table_nodes,
                }],
            });
        }

        Ok(root)
    }

    async fn close(self) {
        self.pool.close().await;
    }
}
