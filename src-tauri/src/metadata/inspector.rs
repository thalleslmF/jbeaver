use crate::db::manager::ConnectionManager;
use crate::db::types::*;
use crate::db::error::DbError;

pub struct SchemaInspector;

impl SchemaInspector {
    pub async fn get_table_info(
        manager: &ConnectionManager,
        conn_name: &str,
        schema: &str,
        table: &str,
    ) -> Result<TableInfo, DbError> {
        let columns = manager.get_table_columns(conn_name, schema, table).await?;

        Ok(TableInfo {
            name: table.to_string(),
            schema: schema.to_string(),
            table_type: "TABLE".to_string(),
            columns,
            indexes: vec![],
            foreign_keys: vec![],
            row_count: None,
        })
    }

    pub async fn search_tables(
        manager: &ConnectionManager,
        conn_name: &str,
        pattern: &str,
    ) -> Result<Vec<String>, DbError> {
        Ok(vec![])
    }

    pub fn describe_table_info(info: &TableInfo) -> String {
        let mut desc = format!("📋 {} ({})\n", info.name, info.schema);
        desc.push_str("Columns:\n");
        for col in &info.columns {
            let pk = if col.is_pk { "🔑 " } else { "   " };
            let nullable = if col.nullable { "NULL" } else { "NOT NULL" };
            let auto = if col.is_auto_increment { " AUTO_INCREMENT" } else { "" };
            desc.push_str(&format!("  {}{:<20} {:<15} {}{}\n",
                pk, col.name, col.data_type, nullable, auto));
        }
        if !info.indexes.is_empty() {
            desc.push_str("\nIndexes:\n");
            for idx in &info.indexes {
                desc.push_str(&format!("  {}{} ({})\n",
                    if idx.primary { "🔑 " } else if idx.unique { "🎯 " } else { "   " },
                    idx.name, idx.columns.join(", ")));
            }
        }
        if !info.foreign_keys.is_empty() {
            desc.push_str("\nForeign Keys:\n");
            for fk in &info.foreign_keys {
                desc.push_str(&format!("  {} -> {}.{}.{}\n",
                    fk.column_name, fk.referenced_schema, fk.referenced_table, fk.referenced_column));
            }
        }
        desc
    }
}
