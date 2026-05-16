# M1.4 — SQLite Driver

**Marco:** M1 — Engine de Conexões
**Dependências:** M1.1
**Status:** ✅ COMPLETO

## Objetivo

SqliteDriver usando rusqlite::Connection. Schema via sqlite_master e PRAGMA.

## Implementação

`SqliteDriver { conn: Mutex<Connection> }` — WAL mode + foreign_keys ON.

Queries:
- sqlite_master para tables/views (filtra sqlite_% tables)
- PRAGMA table_info, PRAGMA index_list, PRAGMA index_info, PRAGMA foreign_key_list
- Schema tree simplificado (main -> main -> tables)

## Critério de Aceite

```bash
cargo check 2>&1
```

## Edge Cases

- :memory: database
- sqlite_autoindex detection
- SQLite não tem schemas separados (sempre "main")