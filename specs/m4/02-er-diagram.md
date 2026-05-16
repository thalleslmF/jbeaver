# M4.2 — ER Diagram

**Marco:** M4 — Exportação + ER Diagram
**Dependências:** M4.1
**Status:** ❌ PENDENTE

## Objetivo

Diagrama ER automático via Canvas/SVG. Tabelas como retângulos, FKs como setas, pan+zoom.

## Implementação

Frontend: Canvas/SVG puro (sem libs pesadas).
- Força dirigida para layout automático
- Tabelas: retângulos com header (nome), colunas listadas, PK 🔑, FK setas
- Pan + zoom com scroll wheel
- Export PNG

## Critério de Aceite

Diagrama renderizado com dados reais de uma conexão PostgreSQL.

## Edge Cases

- Muitas tabelas (20+) — clustering/simplificação
- Self-referencing FKs
- Circular FKs