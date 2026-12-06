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
| `/projects` | Case studies, by `order` |
| `/projects/{slug}` | One case study; unknown slug is 404 |

## Content

Case studies live in `content/systems/<slug>.md`: TOML front matter between `+++` lines, then Markdown.
`<!-- decision:N -->` places the N-th `[[decisions]]` entry in the body. Each case study has a `track`
(`backend`, `product`, `tooling`) and a `status`, and every metric names the file in its project's repository
it comes from. `build.rs` validates and renders them at compile time; bad content fails the build.

## Licence

The code is licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.

The content in `content/` and all images are © Rusmir Skopljak, all rights reserved. They are not covered
by the code licences.
