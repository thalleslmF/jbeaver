# M0.3 — Estrutura Inicial do Backend Rust

**Marco:** M0 — Setup do Projeto
**Dependências:** M0.1
**Status:** ✅ COMPLETO

## Objetivo

Estrutura de diretórios e módulos Rust: db/, query/, metadata/, export/.

## TDD

Cada módulo deve compilar com `cargo check` mesmo sem implementação.

## Implementação

```
src-tauri/src/
├── db/
│   ├── mod.rs
│   ├── manager.rs       # ConnectionManager
│   ├── error.rs         # DbError enum
│   ├── types.rs         # ConnectionConfig, QueryResult
│   └── drivers/
│       ├── mod.rs       # DatabaseDriver trait
│       ├── postgres.rs  # PostgresDriver
│       ├── mysql.rs     # MySqlDriver
│       └── sqlite.rs    # SqliteDriver
├── query/
│   ├── mod.rs
│   └── executor.rs
├── metadata/
│   ├── mod.rs
│   └── inspector.rs
├── export/
│   ├── mod.rs
│   └── exporter.rs
└── lib.rs              # Tauri commands + run()
```

Cada módulo declara `pub mod X` no `mod.rs` pai.

## Critério de Aceite

```bash
cargo check  # deve passar
```

## Edge Cases

- Rust edition 2021 vs 2024
- Module visibility (pub(crate) vs pub)
