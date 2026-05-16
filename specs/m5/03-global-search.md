# M5.3 — Global Search

**Marco:** M5 — SSH Tunnel + Extras
**Dependências:** M2
**Status:** ❌ PENDENTE

## Objetivo

Buscar tabelas/colunas pelo nome em todas as conexões ativas.

## Implementação

Backend: search_tables/search_columns em todas as conexões ativas.
Frontend: search bar no SchemaBrowser, resultados agrupados por conexão.

## Critério de Aceite

Buscar "user" encontra tabelas users, user_roles, etc.

## Edge Cases

- ILIKE (case insensitive) vs LIKE
- Busca em conexões SQLite vs PostgreSQL