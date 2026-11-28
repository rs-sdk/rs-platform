# Architecture decisions

## Decision 1: Rust owns application behavior

Business rules and use cases live under `crates/`. Tauri commands and Axum handlers are transport adapters only. Do not put business logic in React components, Tauri command handlers, or HTTP handlers.

## Decision 2: React is the shared presentation layer

The same Vite-built frontend is used by the Tauri shell and by a browser deployment. `src/lib/api.ts` selects a transport at runtime. UI modules must call this API boundary rather than importing Tauri APIs directly.

## Decision 3: Keep transports optional

A desktop/mobile build can work without the Axum server. A hosted web build calls the Axum service. Shared Rust use cases should not depend on Tauri, Axum, HTTP types, or browser APIs.

## Decision 4: Storage is an adapter behind an application port

`starter-application::notes` defines the `NoteRepository` port; `starter-storage` implements it (`SqliteNoteRepository` via SQLx, `MemoryNoteRepository` for tests). Transport adapters (Axum, Tauri) are the composition root: they construct the repository and inject it as `Arc<dyn NoteRepository>`. Domain/application crates never see SQLx types. The first real entity is `Note` (`crates/domain`); contracts expose `NoteDto`/`CreateNoteRequest` with camelCase JSON.

## Decision 5: Platform-specific code is isolated

Add macOS, Windows, Linux, iOS, and Android integrations behind `starter-platform` or platform-specific Tauri plugins. Use explicit capability permissions and test each platform independently.

## Dependency direction

`domain` <- `application` <- transport adapters (`desktop-app`, `web-server`).

`contracts` is a serialization boundary shared by adapters and the frontend schema. Infrastructure and storage are implementation details; avoid allowing them to leak into domain types.

## Future SQLite design notes

When more entities appear, keep the same pattern: define the port in `starter-application`, implement it in `starter-storage`, and inject `Arc<dyn …>` at the transport layer.

- Migrations are embedded SQL applied on connect (`SqliteNoteRepository::connect`); move to versioned migration files (e.g. `sqlx::migrate!`) once the schema grows.
- Decide ownership per entity: single-user local DB on desktop/mobile vs. server-owned DB for web deployments. Do not share one database file across Tauri and Axum processes.
- Evaluate encryption (e.g. SQLCipher) only if the threat model requires it; it changes the build and key-management story.
- `:memory:` SQLite databases are per-connection — the repository pins the pool to one connection for in-memory URLs.
- SQLx is async, so repository calls must stay on async contexts; never wrap them in blocking calls on Tokio worker threads.
