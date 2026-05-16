# M6.1 — Dark/Light Themes

**Marco:** M6 — Polimento + Release
**Dependências:** M0
**Status:** ❌ PENDENTE

## Objetivo

Suporte a temas dark e light via CSS variables + toggle.

## Implementação

`app.css` com variáveis CSS (--bg-primary, --accent, --text, etc).
Toggle via Svelte store, preferência salva em localStorage.

## Edge Cases

- Sistema preference (prefers-color-scheme)
- Transição suave