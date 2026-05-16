# M1.5 — ConnectionManager

**Marco:** M1 — Engine de Conexões
**Dependências:** M1.1-M1.4
**Status:** ✅ PARCIAL

## Objetivo

ConnectionManager com RwLock<HashMap> de conexões + configs. Persistência em JSON.

## Implementação

```rust
pub struct ConnectionManager {
    connections: RwLock<HashMap<String, Box<dyn DatabaseDriver>>>,
    configs: RwLock<HashMap<String, ConnectionConfig>>,
    config_path: PathBuf,  // ~/.config/jbeaver/connections.json
}
```

**Métodos:** connect, test_connection, disconnect, get_connection, execute_query,
get_schema_tree, get_table_columns, list_connections, save_configs, load_configs.

### Pendente:
- [ ] Criptografar senhas no JSON (aes-gcm)
- [ ] SSH tunnel lifecycle