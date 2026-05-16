use async_trait::async_trait;
use sqlx::postgres::PgPoolOptions;
use crate::db::drivers::DatabaseDriver;
use crate::db::types::*;
use crate::db::error::DbError;

pub struct PostgresDriver {
    pool: sqlx::PgPool,
}

#[async_trait]
impl DatabaseDriver for PostgresDriver {
    async fn connect(config: &ConnectionConfig) -> Result<Self, DbError> {
        let host = config.host.as_deref().unwrap_or("localhost");
        let port = config.port.unwrap_or(5432);
        let database = config.database.as_deref().unwrap_or("postgres");
        let username = config.username.as_deref().unwrap_or("postgres");
        let password = config.password.as_deref().unwrap_or("");

        let conn_str = format!(
            "postgresql://{}:{}@{}:{}/{}",
            username, password, host, port, database
        );

        let pool = PgPoolOptions::new()
            .max_connections(5)
            .connect(&conn_str)
            .await
            .map_err(|e| DbError::ConnectionFailed(e.to_string()))?;

        Ok(PostgresDriver { pool })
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
            return Ok(QueryResult {
                columns: vec![],
                rows: vec![],
                row_count: 0,
                duration_ms: duration,
                truncated: false,
            });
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

        let row_count = result_rows.len();

        Ok(QueryResult {
            columns,
            rows: result_rows,
            row_count,
            duration_ms: duration,
            truncated: limit.map(|l| row_count >= l).unwrap_or(false),
        })
    }

    async fn get_databases(&self) -> Result<Vec<String>, DbError> {
        let rows: Vec<(String,)> = sqlx::query_as(
            "SELECT datname FROM pg_database WHERE datistemplate = false ORDER BY datname"
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(|r| r.0).collect())
    }

    async fn get_schemas(&self, _database: Option<&str>) -> Result<Vec<String>, DbError> {
        let rows: Vec<(String,)> = sqlx::query_as(
            "SELECT schema_name FROM information_schema.schemata \
             WHERE schema_name NOT IN ('pg_catalog', 'information_schema', 'pg_toast') \
             ORDER BY schema_name"
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(|r| r.0).collect())
    }

    async fn get_tables(&self, schema: &str) -> Result<Vec<(String, String)>, DbError> {
        let rows: Vec<(String, String)> = sqlx::query_as(
            "SELECT table_name, table_type FROM information_schema.tables \
             WHERE table_schema = $1 ORDER BY table_name"
        )
        .bind(schema)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows)
    }

    async fn get_table_columns(&self, schema: &str, table: &str) -> Result<Vec<ColumnInfo>, DbError> {
        let rows: Vec<(String, String, String, String, Option<String>, Option<String>)> = sqlx::query_as(
            "SELECT c.column_name, c.data_type, c.is_nullable, \
                    COALESCE(c.character_maximum_length::text, ''), \
                    c.column_default, \
                    pgd.description \
             FROM information_schema.columns c \
             LEFT JOIN pg_catalog.pg_description pgd ON \
                pgd.objsubid = c.ordinal_position AND \
                pgd.objoid = (SELECT oid FROM pg_catalog.pg_class WHERE relname = $2 AND relnamespace = \
                    (SELECT oid FROM pg_catalog.pg_namespace WHERE nspname = $1)) \
             WHERE c.table_schema = $1 AND c.table_name = $2 \
             ORDER BY c.ordinal_position"
        )
        .bind(schema)
        .bind(table)
        .fetch_all(&self.pool)
        .await?;

        let pk_columns: Vec<String> = sqlx::query_scalar(
            "SELECT kcu.column_name \
             FROM information_schema.key_column_usage kcu \
             JOIN information_schema.table_constraints tc ON \
                kcu.constraint_name = tc.constraint_name \
             WHERE tc.constraint_type = 'PRIMARY KEY' \
                AND kcu.table_schema = $1 AND kcu.table_name = $2"
        )
        .bind(schema)
        .bind(table)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|(name, data_type, nullable, _char_len, default, comment)| ColumnInfo {
                name,
                data_type,
                nullable: nullable == "YES",
                is_pk: pk_columns.contains(&name),
                is_auto_increment: default.as_deref().map(|d| d.contains("nextval")).unwrap_or(false),
                default,
                comment,
            })
            .collect())
    }

    async fn get_table_indexes(&self, schema: &str, table: &str) -> Result<Vec<IndexInfo>, DbError> {
        let rows: Vec<(String, String, bool, bool)> = sqlx::query_as(
            "SELECT i.relname AS index_name, \
                    a.attname AS column_name, \
                    ix.indisunique, \
                    ix.indisprimary \
             FROM pg_index ix \
             JOIN pg_class i ON i.oid = ix.indexrelid \
             JOIN pg_class t ON t.oid = ix.indrelid \
             JOIN pg_attribute a ON a.attrelid = t.oid AND a.attnum = ANY(ix.indkey) \
             JOIN pg_namespace n ON n.oid = t.relnamespace \
             WHERE n.nspname = $1 AND t.relname = $2 \
             ORDER BY index_name, a.attnum"
        )
        .bind(schema)
        .bind(table)
        .fetch_all(&self.pool)
        .await?;

        let mut index_map: std::collections::HashMap<String, (Vec<String>, bool, bool)> = std::collections::HashMap::new();
        for (name, col, unique, primary) in rows {
            let entry = index_map.entry(name).or_insert_with(|| (vec![], unique, primary));
            entry.0.push(col);
        }

        Ok(index_map
            .into_iter()
            .map(|(name, (columns, unique, primary))| IndexInfo {
                name,
                columns,
                unique,
                primary,
            })
            .collect())
    }

    async fn get_foreign_keys(&self, schema: &str, table: &str) -> Result<Vec<ForeignKeyInfo>, DbError> {
        let rows: Vec<(String, String, String, String, String, Option<String>, Option<String>)> = sqlx::query_as(
            "SELECT tc.constraint_name, \
                    kcu.column_name, \
                    ccu.table_schema AS ref_schema, \
                    ccu.table_name AS ref_table, \
                    ccu.column_name AS ref_column, \
                    rc.update_rule, rc.delete_rule \
             FROM information_schema.table_constraints tc \
             JOIN information_schema.key_column_usage kcu ON tc.constraint_name = kcu.constraint_name \
             JOIN information_schema.constraint_column_usage ccu ON tc.constraint_name = ccu.constraint_name \
             JOIN information_schema.referential_constraints rc ON tc.constraint_name = rc.constraint_name \
             WHERE tc.constraint_type = 'FOREIGN KEY' \
                AND tc.table_schema = $1 AND tc.table_name = $2"
        )
        .bind(schema)
        .bind(table)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|(name, col, ref_schema, ref_table, ref_col, update_rule, delete_rule)| ForeignKeyInfo {
                constraint_name: name,
                column_name: col,
                referenced_schema: ref_schema,
                referenced_table: ref_table,
                referenced_column: ref_col,
                on_delete: delete_rule,
                on_update: update_rule,
            })
            .collect())
    }

    async fn get_schema_tree(&self) -> Result<Vec<DatabaseNode>, DbError> {
        let databases = self.get_databases().await?;
        let mut root = Vec::new();

        for db_name in databases {
            let schemas = self.get_schemas(Some(&db_name)).await?;
            let mut schema_nodes = Vec::new();

            for schema_name in schemas {
                let tables = self.get_tables(&schema_name).await?;
                let table_nodes: Vec<DatabaseNode> = tables
                    .into_iter()
                    .map(|(name, table_type)| DatabaseNode {
                        name,
                        kind: if table_type == "VIEW" { NodeKind::View } else { NodeKind::Table },
                        children: vec![],
                    })
                    .collect();

                schema_nodes.push(DatabaseNode {
                    name: schema_name,
                    kind: NodeKind::Schema,
                    children: table_nodes,
                });
            }

            root.push(DatabaseNode {
                name: db_name,
                kind: NodeKind::Database,
                children: schema_nodes,
            });
        }

        Ok(root)
    }

    async fn close(self) {
        self.pool.close().await;
    }
}
