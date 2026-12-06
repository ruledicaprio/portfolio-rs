# portfolio-rs

Rust rewrite of rusmirskopljak.com: Axum on Cloudflare Workers via `workers-rs`.

Docs: [plan](docs/plan.md) · [decisions](docs/decisions.md) · [stages](docs/stages.md) · [handoff](docs/handoff.md)

## Run

```sh
rustup target add wasm32-unknown-unknown
cargo test                     # router tests, native
npx wrangler@4 dev             # http://localhost:8787 (builds via worker-build)
npx wrangler@4 deploy          # -> rusmir-portfolio-next.<account>.workers.dev
```

## Routes

| Path | Response |
|---|---|
| `/` | HTML |
| `/healthz` | `ok` |
