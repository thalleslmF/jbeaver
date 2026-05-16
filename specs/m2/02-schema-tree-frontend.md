# M2.2 — Frontend: Schema Browser + Tree View

**Marco:** M2 — Navegador de Schema
**Dependências:** M2.1
**Status:** ✅ COMPLETO

## Objetivo

Tree view interativa mostrando Databases > Schemas > Tables/Views. Ícones por tipo e expand/colapse.

## Implementação

**SchemaBrowser.svelte** — carrega schema tree via invoke('get_schema_tree').
**TreeNode.svelte** — componente recursivo com toggle por nome.
**Sidebar.svelte** — alterna entre visão connections/schema.

## Edge Cases

- Schema tree vazia (sem conexões)
- Nós com mesmo nome em schemas diferentes