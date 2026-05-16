# M3.2 — Frontend: SQL Editor + Result Table

**Marco:** M3 — SQL Editor
**Dependências:** M2.2
**Status:** ✅ COMPLETO

## Objetivo

SQL Editor com textarea + Result Table com sorting e formatação.

## Implementação

**SqlEditor.svelte** — textarea com auto-resize, Ctrl+Enter executa, placeholder "Enter SQL query...".
**ResultTable.svelte** — tabela com sticky header, row numbers, sort por coluna, duratio/row count, NULL styling.
**QueryPanel.svelte** — abas múltiplas (add/remove queries).
**stores/index.ts** — queryTabs, activeTab, addQueryTab, removeQueryTab, updateTabResult, updateTabError, setTabLoading.

## Pendente
- [ ] CodeMirror 6 com syntax highlight
- [ ] Autocomplete (tables, columns, keywords)
- [ ] Virtual scrolling para DataGrid (TanStack Table)
- [ ] Query history