# M1.1 — Driver Trait + Tipos Base

**Marco:** M1 — Engine de Conexões
**Dependências:** M0
**Status:** ✅ COMPLETO

## Objetivo

Trait async `DatabaseDriver` e todos os tipos de dados compartilhados (ConnectionConfig, DbKind, QueryResult, ColumnInfo, DatabaseNode, etc).

## TDD

```rust
// ConnectionConfig deve serializar/deserializar
// DbKind deve mapear para portas padrão
// DatabaseDriver trait deve compilar com implementação mock
```

## Implementação

**src-tauri/src/db/drivers/mod.rs** — `DatabaseDriver` trait:
- `connect`, `ping`, `query`, `get_databases`, `get_schemas`, `get_tables`
- `get_table_columns`, `get_table_indexes`, `get_foreign_keys`, `get_schema_tree`, `close`

**src-tauri/src/db/types.rs** — Tipos serde:
- `DbKind` (Postgres, MySQL, SQLite)
- `ConnectionConfig` (name, kind, host, port, database, username, password, ssl_mode, ssh_tunnel, file_path)
- `SslMode`, `SshConfig`, `SshAuth`
- `QueryResult` (columns, rows, row_count, duration_ms, truncated)
- `ColumnMeta`, `ColumnInfo`, `IndexInfo`, `ForeignKeyInfo`, `TableInfo`
- `DatabaseNode`, `NodeKind`

**src-tauri/src/db/error.rs** — `DbError` enum com thiserror.

## Critério de Aceite

```bash
cargo check 2>&1
```

## Edge Cases

- SSL modes: Disable, Prefer, Require, VerifyCa, VerifyFull
- SSH auth: password vs private key (+ passphrase)
- SQLite: file_path + port=0
