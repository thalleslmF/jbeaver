# M1.3 — MySQL Driver

**Marco:** M1 — Engine de Conexões
**Dependências:** M1.1
**Status:** ✅ COMPLETO

## Objetivo

MySqlDriver usando sqlx::mysql::MySqlPool. Dialeto MySQL (SHOW DATABASES, ? binds).

## Implementação

`MySqlDriver { pool: sqlx::MySqlPool }` — PgPool equivalente com mysql.

Queries:
- SHOW DATABASES para listar databases
- information_schema com ? bind para schemas/tables/columns/indexes/FKs
- MySQL treats databases = schemas

## Critério de Aceite

```bash
cargo check 2>&1
```

## Edge Cases

- MySQL vs MariaDB diferenças em information_schema
- SHOW DATABASES sem privilégios retorna databases acessíveis