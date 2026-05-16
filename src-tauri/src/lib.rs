use jbeaver_lib::db::manager::ConnectionManager;
use jbeaver_lib::db::types::*;
use std::sync::Arc;
use tauri::State;

type AppState = Arc<ConnectionManager>;

#[tauri::command]
async fn connect(
    state: State<'_, AppState>,
    config: ConnectionConfig,
) -> Result<String, String> {
    let name = config.name.clone();
    state.connect(config).await.map_err(|e| e.to_string())?;
    Ok(format!("Connected to {}", name))
}

#[tauri::command]
async fn test_connection(
    state: State<'_, AppState>,
    config: ConnectionConfig,
) -> Result<String, String> {
    state.test_connection(&config).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn disconnect(
    state: State<'_, AppState>,
    name: String,
) -> Result<(), String> {
    state.disconnect(&name).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_connections(
    state: State<'_, AppState>,
) -> Vec<String> {
    state.list_connections().await
}

#[tauri::command]
async fn execute_query(
    state: State<'_, AppState>,
    conn_name: String,
    sql: String,
    limit: Option<usize>,
    offset: Option<usize>,
) -> Result<QueryResult, String> {
    state.execute_query(&conn_name, &sql, limit, offset)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_schema_tree(
    state: State<'_, AppState>,
    conn_name: String,
) -> Result<Vec<DatabaseNode>, String> {
    state.get_schema_tree(&conn_name)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_table_columns(
    state: State<'_, AppState>,
    conn_name: String,
    schema: String,
    table: String,
) -> Result<Vec<ColumnInfo>, String> {
    state.get_table_columns(&conn_name, &schema, &table)
        .await
        .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(Arc::new(ConnectionManager::new()) as AppState)
        .invoke_handler(tauri::generate_handler![
            connect,
            test_connection,
            disconnect,
            list_connections,
            execute_query,
            get_schema_tree,
            get_table_columns,
        ])
        .run(tauri::generate_context!())
        .expect("error while running JBeaver");
}
