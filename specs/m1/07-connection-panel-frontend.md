# M1.7 — Frontend: Connection Panel

**Marco:** M1 — Engine de Conexões
**Dependências:** M1.6
**Status:** ✅ COMPLETO

## Objetivo

Componente Svelte 5 para gerenciar conexões: dialog de nova conexão, lista, test, connect.

## Implementação

**ConnectionDialog.svelte** — overlay dialog com:
- Connection name, DB type selector (Postgres/MySQL/SQLite)
- Host/Port/Database/Username/Password para client-server
- File path para SQLite
- Botões Test Connection + Connect
- Invoke via @tauri-apps/api/core

**stores/index.ts** — connections Map, activeConnection, showConnectionDialog.

## Critério de Aceite

UI funcional com npm run dev.

## Edge Cases

- Porta muda automático ao trocar DB type
- SQLite mostra file picker em vez de host/port