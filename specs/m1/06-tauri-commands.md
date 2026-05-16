# M1.6 — Tauri Commands de Conexão

**Marco:** M1 — Engine de Conexões
**Dependências:** M1.5
**Status:** ✅ COMPLETO

## Objetivo

Comandos Tauri registrados em lib.rs: connect, test_connection, disconnect, list_connections, execute_query, get_schema_tree, get_table_columns.

## Implementação

```rust
#[tauri::command] async fn connect(state, config) -> Result<String, String>
#[tauri::command] async fn test_connection(state, config) -> Result<String, String>
#[tauri::command] async fn disconnect(state, name) -> Result<(), String>
#[tauri::command] async fn list_connections(state) -> Vec<String>
#[tauri::command] async fn execute_query(state, conn_name, sql, limit, offset)
#[tauri::command] async fn get_schema_tree(state, conn_name)
#[tauri::command] async fn get_table_columns(state, conn_name, schema, table)
```

Com ConnectionManager como State (Arc).

## Edge Cases

- Erros retornados como String (Tauri limitação)
- State lifetime management