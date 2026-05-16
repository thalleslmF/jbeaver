# M1.2 — PostgreSQL Driver

**Marco:** M1 — Engine de Conexões
**Dependências:** M1.1
**Status:** ✅ COMPLETO

## Objetivo

Implementar PostgresDriver usando sqlx::postgres::PgPool. Queries via information_schema para metadados.

## TDD

```rust
// PostgresDriver::connect com config válida deve retornar Ok
// ping() deve retornar Ok se conectado
// query() deve retornar QueryResult com columns e rows
// get_databases() deve listar pg_database (exceto templates)
```

## Implementação

`PostgresDriver { pool: sqlx::PgPool }` — conexão via PgPoolOptions, max 5 connections.
Queries SQL para metadados usando information_schema com bind param $1.

**Métodos implementados:**
- connect, ping, query (com LIMIT/OFFSET), get_databases, get_schemas
- get_tables, get_table_columns (com PK detection via pg_description)
- get_table_indexes, get_foreign_keys, get_schema_tree, close

## Critério de Aceite

```bash
cargo check 2>&1
```

## Edge Cases

- pg_catalog/information_schema schemas filtrados
- pg_description vazio (LEFT JOIN)
- nextval detection para auto_increment