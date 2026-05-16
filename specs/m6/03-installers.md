# M6.3 — Instaladores + Documentação

**Marco:** M6 — Polimento + Release
**Dependências:** Todos anteriores
**Status:** ❌ PENDENTE

## Objetivo

Build de release com Tauri bundle: deb, rpm, AppImage, dmg, msi. Documentação de uso.

## Implementação

Tauri config para bundler:
```json
"bundle": { "identifier": "com.jbeaver.app", "targets": ["deb", "rpm", "appimage", "dmg", "msi"] }
```

Documentação: README.md, docs/getting-started.md, docs/connections.md, docs/architecture.md.

## Edge Cases

- Code signing no macOS e Windows
- Icon set em múltiplos tamanhos