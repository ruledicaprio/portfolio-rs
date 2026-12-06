# Decisions

Where these differ from [plan.md](plan.md), these win.

## Owner decisions (2026-12-06)

| Topic | Decision |
|---|---|
| Rewrite | Rust + HTMX replaces the Astro site once at parity; Astro stays live until then |
| Repo | `portfolio-rs` at `$PROJECTS_ROOT\portfolio-rs`; GitHub `ruledicaprio/portfolio-rs`, public, created 2026-12-06 |
| Hosting | Cloudflare Workers via `workers-rs` (assumed; owner did not object) |
| Experience | The site says **13 years** (the Astro hero says "Fourteen years"; not to be carried over) |
| Case studies | The 7 in [plan.md](plan.md#content-inventory); mailbox-digest left out for now |
| Licence | Code `MIT OR Apache-2.0` (`LICENSE-MIT`, `LICENSE-APACHE`). `content/` and images: all rights reserved, stated in the README |
| Working mode | One stage per prompt; work stays uncommitted until the owner reviews |
| Git identity | `ruledicaprio <rusmirskopljak@gmail.com>`, set in the repo. No AI attribution lines in commits or PRs |

## Technical decisions

| Topic | Decision | Why |
|---|---|---|
| Axum on Workers | `worker` 0.9 with `http` + `axum`; `fetch` calls `router().call(req)` | Plain `axum::Router`, so routes are tested natively with `tower::ServiceExt::oneshot`, no Cloudflare needed |
| Crate type | `cdylib` + `rlib` | `cdylib` for the Worker, `rlib` for native tests |
| Release profile | `opt-level = "s"`, `lto = true`, `codegen-units = 1`; **no** `strip = true` | `strip` removes the `target_features` section wasm-bindgen reads; wasm-opt already shrinks the output |
| Build command | `cargo install -q worker-build@~0.9 && worker-build --release` | wrangler runs it through `cmd.exe` on Windows, where `^` is the escape character: `@^0.9` arrives as `@0.9` and cargo rejects it. `~0.9` means the same here |
| Content (Stage 2) | `build.rs` parses and validates front matter, renders Markdown to HTML, emits `&'static` Rust data | Bad content fails the build, not a page; no Markdown or TOML parser in the Worker |
| Markdown options | `pulldown-cmark` with tables and smart punctuation | Astro renders MDX with GFM tables and smartypants by default; the ported prose renders the same (curly quotes, dashes) |
| Island markers | `<!-- island:name -->` passes through as an HTML comment | Renders nothing until Stage 5, and stays findable in the output |

## Environment findings (laptop)

- **sccache 0.17–0.19 breaks wasm builds on Windows.** Cargo passes long rustc command lines as an
  `@argfile`; those versions expand it and spawn `rustc.exe` with ~44,000 characters (limit 32,767), failing
  on `web-sys`. Fixed in 0.20.0 (mozilla/sccache PR #3026). Laptop updated 0.18.0 → 0.21.0 via scoop on
  2026-12-06 and verified with a wasm build of `web-sys` through sccache. Desktop
  (`D:\DevCache\cargo\bin\sccache.exe`) updated by the owner the same day; the first
  `cargo install sccache --locked` could not replace the running exe (`os error 5`), so install with
  `sccache --stop-server` and the wrapper off.
- `RUSTC_WRAPPER` is a user environment variable on the laptop (scoop shim), and an env var beats any
  `.cargo/config.toml`. The repo-local `.cargo/config.toml` with `rustc-wrapper = ""` was a workaround and is
  no longer needed after the sccache update; the owner deletes it (Claude's remote tools may not write
  `.cargo/`).
- Scoop downloads failed with HTTP 401 from a process-scope `GITHUB_TOKEN` in the Desktop Commander shell
  (not in the user environment). Removing it for that process fixed the download.
- wrangler logs: `C:\Users\Rusmir\AppData\Roaming\xdg.config\.wrangler\logs` (connected to Claude sessions).

## Dependencies

Approved for Stage 1.

| Crate | Where | Licence |
|---|---|---|
| `axum` 0.8, default features off | runtime | MIT |
| `worker` 0.9, `http` + `axum` | runtime | Apache-2.0 |
| `tower-service` 0.3 | runtime | MIT |
| `tokio` (macros, rt), `tower` (util), `http-body-util` | dev | MIT |

Approved 2026-12-06 for Stage 2: `askama` 0.16 (runtime, MIT OR Apache-2.0);
`serde` 1 with `derive` (MIT OR Apache-2.0), `toml` 1 (MIT OR Apache-2.0), `pulldown-cmark` 0.13 (MIT), all three as build-dependencies only.

## Open

- alarmi pins sccache: raise the pin to >= 0.20. Tracked in an issue in `ruledicaprio/alarmi`.
