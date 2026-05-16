# JBeaver — Universal Database Client in Rust

> Spec de engenharia e plano de implementação.
> **Stack:** Tauri v2 (Rust backend) + Svelte 5 (frontend) + sqlx + tokio
> **Público-alvo:** Desenvolvedores que precisam de um cliente DB rápido, leve e cross-platform, similar ao DBeaver.
> **Sobre o nome:** JBeaver (pronuncia-se "já-ver") — o "J" vem de Java (como o DBeaver original), "Beaver" mantém o espírito. É um trocadilho: o DBeaver original é Java, o JBeaver é Rust.

---

## 1. Visão Geral

**JBeaver** é um cliente de banco de dados universal escrito em Rust com shell desktop Tauri.
Suporta PostgreSQL, MySQL, MariaDB e SQLite no MVP, com arquitetura extensível para adicionar
Oracle, MSSQL, CockroachDB e outros via trait `DatabaseDriver`.

### Diferenciais sobre o DBeaver original (Java):
- Binário único (~15 MB vs ~300 MB do DBeaver)
- Startup instantânea (Java vs Rust native)
- Menor consumo de RAM (tipicamente <100 MB vs 500 MB+)
- Instalação com um comando: `cargo install dbeaver-rs` ou download único

### Arquitetura

```
+------------------------------------------+
|  Frontend Web (Svelte 5)                 |
|  - Connection Panel                      |
|  - SQL Editor (CodeMirror 6)            |
|  - Data Grid (virtual scrolling)         |
|  - Schema Browser (tree view)            |
|  - ER Diagram (canvas/SVG)               |
+------------------------------------------+
       | IPC (Tauri invoke / events)
+------------------------------------------+
|  Rust Backend                             |
|  - db::ConnectionManager (pool registry) |
|  - db::drivers (Postgres, MySQL, SQLite) |
|  - query::Executor (async query engine)  |
|  - metadata::SchemaInspector             |
|  - export::Exporter (CSV, JSON, SQL)     |
|  - ssh::TunnelManager                    |
+------------------------------------------+
```

### Decisões Técnicas

| Decisão | Escolha | Motivo |
|---------|---------|--------|
| Desktop shell | Tauri v2 | Build nativo, cross-platform, web UI rica |
| Frontend | Svelte 5 + TypeScript | Menos boilerplate que React, reatividade nativa |
| SQL editor | CodeMirror 6 | Syntax highlight, autocomplete, extensível |
| DB drivers (Rust) | sqlx-core + tokio-postgres + sqlx-mysql + rusqlite | Maduros, async, type-safe |
| Data grid | TanStack Table (virtual) | Performance com milhões de linhas |
| ER diagram | custom Canvas/SVG | Controle total, sem libs pesadas |
| SSH | russh / ssh2 crate | Túneis SSH embutidos |
| Estado frontend | Svelte stores + IndexedDB (configs) | Persistência local |

---

## 2. Milestones

### M0 — Setup do Projeto (1-2 dias)
- Scaffold Tauri + Svelte 5
- CI/CD config (GitHub Actions)
- Estrutura de pacotes Rust
- Configs de lint/build

### M1 — Engine de Conexões (1 semana)
- ConnectionManager com pooling
- Drivers: PostgreSQL, MySQL, SQLite
- Formulário de conexão (host, porta, user, senha, SSL)
- Salvar/carregar conexões (JSON criptografado)
- Test connection / ping

### M2 — Navegador de Schema (1 semana)
- Listar databases/schemas/tables/views
- Tree view interativa (expandir/colapsar)
- Mostrar colunas, tipos, constraints, índices
- Refresh / DnD

### M3 — SQL Editor + Query Runner (2 semanas)
- CodeMirror 6 com syntax highlight multi-dialeto
- Autocomplete (tables, columns, keywords)
- Executar query (Ctrl+Enter)
- Data grid paginado com virtual scrolling
- Historico de queries
- Abas múltiplas

### M4 — Exportação + ER Diagram (1 semana)
- Export CSV, JSON, INSERT SQL
- ER Diagram automático (schema -> canvas)
- Visualizar índices e relações

### M5 — SSH Tunnel + Data Compare (1 semana)
- Túnel SSH para conexões remotas
- Diff entre duas queries/resultados
- Search global (achar tabela por nome)

### M6 — Polimento + Release (1 semana)
- Temas dark/light
- Shortcuts customizáveis
- Instaladores (deb, rpm, dmg, msi, AppImage)
- Página de documentação

---

## 3. Epics & Tasks Detalhadas

### Epic M0: Setup do Projeto

#### Task M0.1: Scaffold Tauri + Svelte 5

```bash
npm create tauri-app@latest dbeaver-rs -- --template svelte-ts
cd dbeaver-rs
npm install
```

**Arquivos criados:**
- `src-tauri/Cargo.toml`
- `src-tauri/src/main.rs`
- `src-tauri/tauri.conf.json`
- `src/` — estrutura Svelte vazia

**Dependências Cargo.toml iniciais:**
```toml
[dependencies]
tauri = { version = "2", features = ["dialog"] }
tauri-plugin-shell = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["full"] }
sqlx = { version = "0.8", features = ["runtime-tokio", "tls-rustls", "postgres", "mysql", "sqlite"] }
rusqlite = { version = "0.32", features = ["bundled"] }
tokio-postgres = { version = "0.7", features = ["with-serde_json-1", "with-chrono-0_4"] }
mysql_async = "0.34"
thiserror = "2"
```

#### Task M0.2: CI/CD + Lint

`.github/workflows/ci.yml` — lint + build matrix (ubuntu, macos, windows).

#### Task M0.3: Estrutura Inicial do Backend Rust

```
src-tauri/src/
├── main.rs              # Entrypoint + comandos Tauri
├── db/
│   ├── mod.rs
│   ├── manager.rs       # ConnectionManager
│   ├── error.rs         # DbError enum
│   ├── types.rs         # ConnectionConfig, QueryResult
│   └── drivers/
│       ├── mod.rs
│       ├── postgres.rs
│       ├── mysql.rs
│       └── sqlite.rs
├── query/
│   ├── mod.rs
│   └── executor.rs
├── metadata/
│   ├── mod.rs
│   └── inspector.rs
└── export/
    ├── mod.rs
    └── exporter.rs
```

---

### Epic M1: Engine de Conexões

#### Task M1.1: Driver trait + tipos base

**`src-tauri/src/db/drivers/mod.rs`** — trait async `DatabaseDriver`:
```rust
#[async_trait]
pub trait DatabaseDriver: Send + Sync {
    async fn connect(config: &ConnectionConfig) -> Result<Self, DbError> where Self: Sized;
    async fn ping(&self) -> Result<(), DbError>;
    async fn query(&self, sql: &str, limit: usize) -> Result<QueryResult, DbError>;
    async fn get_schema_tree(&self) -> Result<Vec<DatabaseNode>, DbError>;
    async fn get_table_columns(&self, schema: &str, table: &str) -> Result<Vec<ColumnInfo>, DbError>;
    async fn get_table_indexes(&self, schema: &str, table: &str) -> Result<Vec<IndexInfo>, DbError>;
    async fn get_foreign_keys(&self, schema: &str, table: &str) -> Result<Vec<ForeignKeyInfo>, DbError>;
    async fn close(self);
}
```

**`src-tauri/src/db/types.rs`** — tipos serde:
- `DbKind` (Postgres, MySQL, SQLite)
- `ConnectionConfig` (name, kind, host, port, database, username, password, ssl_mode, ssh_tunnel)
- `QueryResult` (columns, rows, row_count, duration_ms, truncated)
- `ColumnInfo` (name, data_type, nullable, is_pk, default)
- `DatabaseNode` (name, kind, children)
- `SslMode`, `SshConfig`, `SshAuth`

#### Task M1.2: PostgreSQL driver

`sqlx::postgres::PgPool`. Queries `information_schema` para metadados.

#### Task M1.3: MySQL driver

`sqlx::mysql::MySqlPool`. Dialeto MySQL (`SHOW TABLES`, `DESCRIBE`, etc).

#### Task M1.4: SQLite driver

`rusqlite::Connection`. Schema via `sqlite_master` e `PRAGMA table_info`.

#### Task M1.5: ConnectionManager

```rust
pub struct ConnectionManager {
    connections: RwLock<HashMap<String, Box<dyn DatabaseDriver>>>,
    configs: RwLock<HashMap<String, ConnectionConfig>>,
}
```
Métodos: `connect`, `test`, `get_connection`, `disconnect`, `list_configs`, `save_configs`, `load_configs`.

#### Task M1.6: Tauri Commands de Conexão

Em `main.rs`:
- `connect(name, config)` — connect + store
- `test_connection(config)` — test without saving
- `disconnect(name)`
- `list_connections()`

#### Task M1.7: Frontend — Connection Panel

`ConnectionPanel.svelte`: botão New Connection, dialog com inputs, Test, Save & Connect, lista com status.

---

### Epic M2: Navegador de Schema

#### Task M2.1: Schema Inspector

`metadata/inspector.rs` — `build_tree()`, `get_table_info()`.

#### Task M2.2: Tauri Command get_schema_tree

```rust
#[tauri::command]
async fn get_schema_tree(manager: State<ConnectionManager>, conn_name: String) -> Result<Vec<DatabaseNode>, String>
```

#### Task M2.3: Frontend — SchemaBrowser

Tree view expandível, ícones por tipo, clique mostra colunas, duplo clique executa SELECT.

---

### Epic M3: SQL Editor + Query Runner

#### Task M3.1: QueryExecutor

Async, paginado, com timeout e cancelamento.

#### Task M3.2: Tauri Commands

`execute_query(conn_name, sql, page, page_size)`, `cancel_query(conn_name)`.

#### Task M3.3: Frontend — CodeMirror 6

Syntax highlight SQL, autocomplete (tables + columns), Ctrl+Enter executa.

#### Task M3.4: Abas Múltiplas

Cada aba = query + resultado. Gerenciamento via Svelte store.

#### Task M3.5: DataGrid

TanStack Table: virtual scrolling, colunas redimensionáveis, ordenação, paginação.

#### Task M3.6: Query History

Store Svelte com sidebar lateral. Clique reabre query em nova aba.

---

### Epic M4: Exportação + ER Diagram

#### Task M4.1: Export Engine

Formatos: CSV (delimitador configurável), JSON (pretty/normal), INSERT SQL (batch_size).

#### Task M4.2: Tauri Command export_results

Exporta para temp file, retorna path para download.

#### Task M4.3: Frontend — ER Diagram

Canvas SVG com tabelas como retângulos, colunas listadas, PK (key icon), FK como setas.
Pan + zoom, auto-layout por força dirigida, export PNG.

---

### Epic M5: SSH Tunnel + Extras

#### Task M5.1: SSH Tunnel Manager

`russh`/`ssh2` crate. Abrir túnel, forward porta, gerenciar ciclo de vida.

#### Task M5.2: Data Compare

Diff lado a lado: linhas added/removed/modified com cores.

#### Task M5.3: Global Search

Buscar tabelas/colunas pelo nome em todas as conexões ativas.

---

### Epic M6: Polimento + Release

#### Task M6.1: Dark/Light Themes

CSS variables + toggle. Preferência salva.

#### Task M6.2: Keyboard Shortcuts

Ctrl+Enter (executar), Ctrl+N (nova conexão), Ctrl+W (fechar aba), Ctrl+Tab/F5/etc.

#### Task M6.3: Instaladores

Tauri bundle: deb, rpm, AppImage, dmg, msi.

#### Task M6.4: Documentação

`docs/getting-started.md`, `docs/connections.md`, `docs/architecture.md`.

---

## 4. Roadmap Visual

```
Semana 1  ██░░░░░░░░  M0 + M1 (Setup + Conexões)
Semana 2  ████░░░░░░  M2 (Schema Browser)
Semana 3-4 ██████░░░░  M3 (SQL Editor + DataGrid)
Semana 5  ████████░░  M4 (Export + ER Diagram)
Semana 6  █████████░  M5 (SSH + Extras)
Semana 7  ██████████  M6 (Polimento + Release)
```
