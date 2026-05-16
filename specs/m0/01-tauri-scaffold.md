# M0.1 — Scaffold Tauri v2 + Svelte 5

**Marco:** M0 — Setup do Projeto
**Dependências:** Nenhuma
**Status:** ✅ COMPLETO (main)

## Objetivo

Criar o scaffold inicial do projeto com Tauri v2 + Svelte 5 + TypeScript, estrutura de diretórios Rust e configuração mínima de build.

## TDD

```rust
// Test: verify project structure exists
// src-tauri/Cargo.toml must have tauri 2, sqlx, serde
// src/ must have Svelte entry point
// tauri.conf.json with window config
```

## Implementação

```bash
npm create tauri-app@latest jbeaver -- --template svelte-ts
# src-tauri/Cargo.toml with:
#   tauri 2, serde, tokio, sqlx, rusqlite, thiserror, async-trait
#   tauri-plugin-shell, tauri-plugin-dialog, tauri-plugin-fs
```

**src-tauri/src/lib.rs** — entrypoint com `jbeaver_lib::run()`
**src-tauri/src/main.rs** — `fn main() { jbeaver_lib::run() }`
**Cargo.toml** — dual lib+bin com crate-type `["lib", "cdylib", "staticlib"]`

## Critério de Aceite

```bash
cd ~/jbeaver && cargo check 2>&1 && npm run tauri build -- --no-bundle
```

## Edge Cases

- Tauri v2 mudanças de API entre alpha/beta/stable
- Svelte 5 runes vs Svelte 4 syntax
