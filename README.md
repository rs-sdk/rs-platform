# Rust Cross-Platform Starter

A production-minded starting point for applications that share a Rust core across **desktop (Tauri 2), mobile (Tauri 2), and the browser (React + TypeScript)**.

The repository deliberately separates business logic from Tauri and Axum so the same application services can be used by a native shell or a web API.

## Architecture

```text
React + TypeScript (apps/client)
        |                         |
        | Tauri IPC                | HTTP /api
        v                         v
Tauri 2 shell                Axum server (apps/server)
        |                         |
        +-----------+-------------+
                    v
             Rust application layer
                    |
           domain / contracts / platform
                    |
           storage + infrastructure
```

- `apps/client`: React frontend. It runs as a normal web app or inside Tauri.
- `apps/client/src-tauri`: Tauri 2 desktop/mobile shell and IPC commands.
- `apps/server`: optional Axum API for browser deployments.
- `crates/domain`: platform-independent domain types.
- `crates/application`: use cases and orchestration shared by native and web entry points.
- `crates/contracts`: serializable frontend/API contracts.
- `crates/platform`: small platform identification and OS abstraction layer.
- `crates/storage`: storage implementations (`SqliteNoteRepository` via SQLx) behind repository ports defined in `starter-application`.
- `crates/infrastructure`: shared diagnostics setup.

## Prerequisites

- Rust stable toolchain with `rustfmt` and `clippy` (see `rust-toolchain.toml`). The workspace MSRV is Rust 1.90, required by the pinned Tauri 2 dependencies.
- Node.js **22.12 or newer**.
- pnpm **10.34.9** (pinned via `packageManager` in `package.json`; enable with `corepack enable`).
- Tauri platform prerequisites: https://v2.tauri.app/start/prerequisites/

## Quick start

```bash
# Install JS dependencies (uses the committed pnpm-lock.yaml)
pnpm install --frozen-lockfile

# Start the browser frontend
pnpm dev

# Build and type-check the frontend
pnpm typecheck
pnpm build

# Start the Axum API in another terminal
cargo run -p web-server
```

The browser frontend proxies `/api` to `http://127.0.0.1:8787` during development.

The server exposes `GET /api/health`, `GET /api/notes`, and `POST /api/notes`. Configure it with `BIND_ADDR` (default `127.0.0.1:8787`) and `DATABASE_URL` (default `sqlite://data/app.db`; use `sqlite::memory:` for ephemeral data). The Tauri shell stores notes in `notes.db` under the platform app-data directory.

### Desktop development

```bash
pnpm tauri:dev
```

### Mobile project initialization

Run the initialization command once per target platform on a machine with the relevant SDK installed:

```bash
pnpm tauri:android:init
pnpm tauri:ios:init
```

Then use `pnpm tauri:android:dev` or `pnpm tauri:ios:dev`. Android builds require the Android SDK/NDK; iOS builds require macOS and Xcode. Consult the official Tauri prerequisites before setting up a CI runner.

## Rust workspace commands

```bash
cargo fmt --all --check
cargo clippy --locked --workspace --exclude desktop-app --all-targets -- -D warnings
cargo test --locked --workspace --exclude desktop-app
cargo run -p web-server
```

The desktop crate is excluded from the default Rust checks above because Tauri requires platform-specific system libraries and webview dependencies. Build it on a machine configured for the target OS:

```bash
cargo check -p desktop-app
```

## Frontend / backend boundary

`apps/client/src/lib/api.ts` is the only frontend boundary for core calls:

- In Tauri, it calls the `health`, `notes_list`, and `notes_create` Rust commands through Tauri IPC.
- In a browser, it calls `/api/health`, `/api/notes` on the Axum server.

Keep UI components independent of the transport. Add new features to `crates/application`, expose them through narrow Tauri commands and/or Axum routes, and update the shared contract in `crates/contracts`.

## Performance principles

1. Keep domain and application logic independent of UI frameworks and transport protocols.
2. Keep CPU-heavy work off Tokio's async worker threads; use dedicated blocking work or a bounded Rayon pool when profiling justifies it.
3. Put bounds on queues and concurrent work. Define cancellation and backpressure for streams.
4. Batch IPC calls and send deltas rather than polling large snapshots unnecessarily.
5. Measure cold start, warm start, idle memory, CPU, battery impact, and p50/p95 latency on real target devices.
6. Avoid premature unsafe code and custom allocators. Profile before optimizing.
7. Keep native capabilities minimal and grant permissions only when a feature requires them.

See [docs/architecture.md](docs/architecture.md) and [docs/performance.md](docs/performance.md).

## CI

`.github/workflows/ci.yml` runs two independent jobs on every push to `main` and every pull request:

- **Rust core checks** (`ubuntu-latest`): `cargo fmt --all --check`, `cargo clippy --locked --workspace --exclude desktop-app --all-targets -- -D warnings`, and `cargo test --locked --workspace --exclude desktop-app`. The `desktop-app` crate is excluded here because Tauri needs platform system libraries; it is still a workspace member and must be checked on a configured desktop machine.
- **Frontend checks** (`ubuntu-latest`): pnpm 10.34.9, Node 22, `pnpm install --frozen-lockfile`, `pnpm typecheck`, `pnpm build`.

Both `Cargo.lock` and `pnpm-lock.yaml` are committed so CI and fresh checkouts resolve identical dependency versions.

## Current scope and deliberate TODOs

This is a starter, not a finished application. It includes a shared `Note` entity with SQLite persistence (`SqliteNoteRepository`), a health use case, Tauri IPC commands, Axum routes, a React screen with a notes form, CI scaffolding, and storage abstractions. It does **not** yet include authentication, note update/delete operations, sync, app update signing, push notifications, or OS-specific background services.

Before publishing, configure your application identifier in `apps/client/src-tauri/tauri.conf.json`, add real app icons, review Tauri capabilities/CSP, and configure code signing and release secrets for each platform.

## License

MIT. See [LICENSE](LICENSE).

## Publish to GitHub

This repository is hosted at `github.com/rs-sdk/rs-platform`. To push additional branches or publish a release, use the normal Git/GitHub workflow (`git push`, `gh pr create`). Configure branch protection and required status checks for `main` in the repository settings if desired.
