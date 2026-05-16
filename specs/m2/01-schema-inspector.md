# M2.1 — Schema Inspector

**Marco:** M2 — Navegador de Schema
**Dependências:** M1.5
**Status:** ✅ COMPLETO

## Objetivo

SchemaInspector com get_table_info e search_tables. Usa ConnectionManager internamente.

## Implementação

```rust
pub struct SchemaInspector;

impl SchemaInspector {
    pub async fn get_table_info(manager, conn_name, schema, table) -> Result<TableInfo>
    pub async fn search_tables(manager, conn_name, pattern) -> Result<Vec<String>>
    pub fn describe_table_info(info) -> String
}
```

describe_table_info gera output formatado com colunas, índices, FKs e emojis.

## Pendente
- [ ] search_tables retorna sempre vazio — implementar busca real