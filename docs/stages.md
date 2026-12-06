# Stages

One stage per prompt. A stage is closed only when the owner accepts it. Goal, stack and content inventory:
[plan.md](plan.md). Decisions that override anything here: [decisions.md](decisions.md).

| Stage | Title | Done when | Status |
|---|---|---|---|
| 1 | Scaffold | `cargo test` passes and `wrangler dev` serves `/` and `/healthz` on the laptop | done 2026-12-06 |
| 2 | Content layer | 4 case studies render at `/projects/{slug}` under `wrangler dev`; tests and clippy pass | next |
| 3 | Layout and Tailwind | Pages match the Astro "Console" look side by side | not started |
| 4 | HTMX | `/projects` filters by domain and stack through partials, and works without JS | not started |
| 5 | Islands | MRZ WASM, genset GLB and NOC demo run under the CSP | not started |
| 6 | CV, meta, headers | `/cv` prints to PDF; OG tags, sitemap and CSP headers in place | not started |
| 7 | CI and deploy | GitHub Actions green; `rusmir-portfolio-next` live on workers.dev | not started |
| 8 | New case studies | rusttask, bht-grid-oracle and llm.asm AVX1 port published | not started |

## Stage 1: scaffold (done)

- `Cargo.toml`: `cdylib` + `rlib`; `axum` 0.8 (defaults off), `worker` 0.9 (`http`, `axum`), `tower-service`.
- `src/lib.rs`: `router()` with `/` (HTML from `templates/index.html`) and `/healthz` (`ok`); `#[event(fetch)]`
  calls `router().call(req)`. Three native tests: `/healthz` 200 `ok`, `/` 200 HTML, unknown path 404.
- `wrangler.toml`: Worker `rusmir-portfolio-next`, build via `worker-build`.
- Measured: wasm 342 KB, 106 KB gzipped (release, wasm-opt).
- Verified: `cargo test` 3/3 and `clippy -D warnings` clean; `wrangler dev` 200/200/404 in the Linux
  workspace; `cargo test` and `wrangler dev` on the laptop. Accepted by the owner 2026-12-06.

## Stage 2: content layer

### Scope

1. **Content files.** `content/systems/<slug>.md`, TOML front matter between `+++` lines, Markdown body.
   The slug is the file stem.
2. **Schema**, a port of `rusmirskopljak.com/src/content.config.ts`:

   | Field | Type |
   |---|---|
   | `title`, `tagline`, `role`, `period`, `domain` | string |
   | `order` | integer, unique |
   | `status` | `production` \| `released` \| `prototype` |
   | `repo` | optional URL |
   | `stack` | array of strings |
   | `[[metrics]]` | `label`, `value`, `source` (required, non-empty), `note` (optional) |
   | `[[decisions]]` | `title`, `context`, `options` (array), `decision`, `tradeoff`, `verification` |

3. **Port the 4 MDX case studies** from `rusmirskopljak.com/src/content/systems/`: `alarmi`, `synthpass`,
   `dxf-workbench`, `vikendica`.
   - YAML front matter becomes TOML; `metrics` copy over unchanged, `source` paths included.
   - Each `<DecisionBlock index={N} …/>` becomes a `[[decisions]]` entry in order, and a
     `<!-- decision:N -->` line at its place in the body.
   - Islands become marker lines, rendering nothing until Stage 5: `<!-- island:ingestion-spine -->`,
     `<!-- island:stream-sim -->` (alarmi), `<!-- island:latency-chart -->` (synthpass),
     `<!-- island:cad-canvas -->` (dxf-workbench).
   - `import` lines are dropped. Prose is copied word for word; no facts are changed.
4. **`build.rs`.** Reads `content/systems/*.md`, deserializes the front matter with `serde` + `toml`, renders the
   body with `pulldown-cmark`, splits it at the decision markers, and writes `$OUT_DIR/content.rs` with `&'static`
   data. The build fails on a schema error, a duplicate `order` or slug, an empty `source`, or a decision marker
   count or index that does not match `[[decisions]]`. `cargo:rerun-if-changed=content`.
5. **Runtime model** (`src/content.rs`): `System { slug, title, …, metrics: &'static [Metric],
   decisions: &'static [Decision], body: &'static [Segment] }`, where `Segment` is `Html(&'static str)` or
   `Decision(usize)`. `SYSTEMS` is sorted by `order`; `fn system(slug) -> Option<&'static System>`.
6. **Templates (Askama).** `base.html`, `projects.html`, `project.html`, `decision.html` (included).
   Unstyled semantic HTML only; the look is Stage 3.
7. **Routes.**

   | Route | Response |
   |---|---|
   | `/` | Stage 1 page plus a link to `/projects` |
   | `/projects` | List by `order`: status, period, title, tagline, first 5 of `stack`, link |
   | `/projects/{slug}` | Header (status, domain, title, tagline, role, period, repo link), stack, metrics table with sources, body with decisions in place |
   | `/projects/{unknown}` | 404 |

8. **Licence files.** `LICENSE-MIT`, `LICENSE-APACHE`, `license = "MIT OR Apache-2.0"` in `Cargo.toml`, and a
   README section: code under either licence; `content/` and images all rights reserved.

### Not in scope

Styling, HTMX, islands, the 3 new case studies, the 404 page design, deploy.

### Tests

- Content: 4 systems; slugs `alarmi`, `synthpass`, `dxf-workbench`, `vikendica`; sorted by `order`.
- Every metric has a non-empty `source`; every decision index appears exactly once in its body.
- Routes: `/projects` 200 and lists 4 links; each `/projects/{slug}` 200 and contains its title;
  `/projects/nope` 404; `/healthz` and `/` unchanged.

### Done when

- `cargo test` and `cargo clippy --all-targets -- -D warnings` pass.
- `npx -y wrangler@4 dev` on the laptop serves `/projects` and all 4 case studies.
- The gzipped wasm size is recorded here next to the Stage 1 figure (106 KB).
- The owner has read the 4 ported pages against the live Astro pages.

### Result (2026-12-06, awaiting owner review)

- Measured: wasm 390 KB, **124 KB gzipped** (release, wasm-opt); Stage 1 was 342 KB / 106 KB. +18 KB gzipped
  for Askama and the four case studies as static data.
- `cargo test` 10/10 and `clippy --all-targets -D warnings` clean, in the Linux workspace and on the laptop.
  `wrangler dev` (4.171.0) on both: `/`, `/healthz`, `/projects`, the 4 case studies 200, `/projects/nope` 404.
- Prose checked line for line against the MDX bodies (DecisionBlocks, islands and imports removed); front matter
  and decisions round-tripped through a TOML parser and compared with the YAML/props source.
- `build.rs` rejects, each tried by hand: duplicate `order`, empty `source`, a decision marker twice, missing,
  or out of range, an unknown `status`, an unknown field.
