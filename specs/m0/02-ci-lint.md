# M0.2 — CI/CD + Linting

**Marco:** M0 — Setup do Projeto
**Dependências:** M0.1
**Status:** ✅ COMPLETO

## Objetivo

Pipeline de CI com GitHub Actions: lint (clippy), test, build matrix (ubuntu, macos, windows).

## TDD

Teste de integração: CI passa com `cargo clippy` e `cargo test`.

## Implementação

`.github/workflows/ci.yml`:
```yaml
name: CI
on: [push, pull_request]
jobs:
  build:
    strategy:
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo clippy -- -D warnings
      - run: cargo test
      - run: cargo build --release
```

## Critério de Aceite

Pipeline verde no GitHub Actions.

## Edge Cases

- Windows path separators (\) vs Unix (/)
- Dependências nativas (webkit2gtk no Linux)
