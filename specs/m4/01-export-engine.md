# M4.1 — Export Engine

**Marco:** M4 — Exportação + ER Diagram
**Dependências:** M3
**Status:** ❌ PENDENTE

## Objetivo

Exportar resultados de queries em CSV, JSON, INSERT SQL.

## Implementação

Export module em `src-tauri/src/export/exporter.rs`:
- CSV: delimiter configurável, header row, quote escaping
- JSON: pretty ou compact
- INSERT SQL: batch_size configurável

Tauri command `export_results(conn_name, sql, format, options) -> path`.

## Critério de Aceite

```bash
cargo test -- export
```

## Edge Cases

- Valores NULL vs string "NULL"
- Caracteres especiais em CSV (quotes, newlines)
- JSON escape de tipos complexos