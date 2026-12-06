# Stages

One stage per prompt. A stage is closed only when the owner accepts it. Goal, stack and content inventory:
[plan.md](plan.md). Decisions that override anything here: [decisions.md](decisions.md).

| Stage | Title | Done when | Status |
|---|---|---|---|
| 1 | Scaffold | `cargo test` passes and `wrangler dev` serves `/` and `/healthz` on the laptop | done 2026-12-06 |
| 2 | Content layer | 5 case studies, checked against their repos, render at `/projects/{slug}` under `wrangler dev`; tests and clippy pass | in review, branch `stage-2-content-layer` |
| 3 | Layout and Tailwind | Pages match the Astro "Console" look side by side; projects grouped by track | next, new session |
| 4 | HTMX | `/projects` filters by track, domain and stack through partials, and works without JS | not started |
| 5 | Islands and demos | The demos listed in the Stage 5 section run on their pages under the CSP, within the size budget | not started |
| 6 | CV, meta, headers | `/cv` prints to PDF; OG tags, sitemap and CSP headers in place | not started |
| 7 | CI and deploy | GitHub Actions green; `rusmir-portfolio-next` live on workers.dev | not started |
| 8 | New case studies | bht-grid-oracle and llm.asm AVX1 port published (rusttask moved to Stage 2) | not started |

## Stage 1: scaffold (done)

- `Cargo.toml`: `cdylib` + `rlib`; `axum` 0.8 (defaults off), `worker` 0.9 (`http`, `axum`), `tower-service`.
- `src/lib.rs`: `router()` with `/` (HTML from `templates/index.html`) and `/healthz` (`ok`); `#[event(fetch)]`
  calls `router().call(req)`. Three native tests: `/healthz` 200 `ok`, `/` 200 HTML, unknown path 404.
- `wrangler.toml`: Worker `rusmir-portfolio-next`, build via `worker-build`.
- Measured: wasm 342 KB, 106 KB gzipped (release, wasm-opt).
- Verified: `cargo test` 3/3 and `clippy -D warnings` clean; `wrangler dev` 200/200/404 in the Linux
  workspace; `cargo test` and `wrangler dev` on the laptop. Accepted by the owner 2026-12-06.

## Stage 2: content layer

Reworked on 2026-12-06 after the first review: facts checked against the repos, `track` and the
`development` status added, rusttask added. Owner decisions: [decisions.md](decisions.md#owner-decisions-2026-12-06-stage-2-rework).
Audit: [content-audit.md](content-audit.md).

### Scope

1. **Content files.** `content/systems/<slug>.md`, TOML front matter between `+++` lines, Markdown body.
   The slug is the file stem, `[a-z0-9-]`.
2. **Schema**, a port of `rusmirskopljak.com/src/content.config.ts` plus `track`:

   | Field | Type |
   |---|---|
   | `title`, `tagline`, `role`, `period`, `domain` | string |
   | `order` | integer, unique |
   | `status` | `production` \| `released` \| `development` \| `prototype` |
   | `track` | `backend` \| `product` \| `tooling`, required |
   | `repo` | optional `https://` URL |
   | `stack` | array of strings |
   | `[[metrics]]` | `label`, `value`, `source` (required, non-empty), `note` (optional) |
   | `[[decisions]]` | `title`, `context`, `options` (array), `decision`, `tradeoff`, `verification` |

3. **Five case studies.** `alarmi`, `synthpass`, `vikendica`, `dxf-workbench` ported from
   `rusmirskopljak.com/src/content/systems/*.mdx`, then checked against their repos; `rusttask` written new
   from its `docs/`.
   - YAML front matter becomes TOML. Each `<DecisionBlock index={N} …/>` becomes a `[[decisions]]` entry in
     order, and a `<!-- decision:N -->` line at its place in the body.
   - Islands become marker lines, rendering nothing until Stage 5: `<!-- island:ingestion-spine -->`,
     `<!-- island:stream-sim -->` (alarmi), `<!-- island:latency-chart -->` (synthpass),
     `<!-- island:cad-canvas -->` (dxf-workbench).
   - Every metric `source` is a path in the project's repo; facts that changed are updated; historical
     passages stay as written.
4. **`build.rs`.** Reads `content/systems/*.md`, deserializes the front matter with `serde` + `toml`, renders the
   body with `pulldown-cmark` (tables, smart punctuation), splits it at the decision markers, and writes
   `$OUT_DIR/content.rs` with `&'static` data. The build fails on a schema error (unknown field, unknown
   `status` or `track`, missing field), a duplicate `order` or slug, an empty `source`, a non-https `repo`, or
   decision markers that do not match `[[decisions]]` one to one. `cargo:rerun-if-changed=content`.
5. **Runtime model** (`src/content.rs`): `System { slug, title, …, status, track, metrics, decisions, body }`,
   `Segment` is `Html(&'static str)` or `Decision(usize)`. `SYSTEMS` is sorted by `order`;
   `fn system(slug) -> Option<&'static System>`.
6. **Templates (Askama).** `base.html`, `projects.html`, `project.html`, `decision.html` (included).
   Unstyled semantic HTML only; the look is Stage 3.
7. **Routes.**

   | Route | Response |
   |---|---|
   | `/` | Stage 1 page plus a link to `/projects` |
   | `/projects` | List by `order`: track, status, period, title, tagline, first 5 of `stack`, link |
   | `/projects/{slug}` | Header (track, status, domain, title, tagline, role, period, repo link), stack, metrics table with sources, body with decisions in place |
   | `/projects/{unknown}` | 404 |

8. **Licence files.** `LICENSE-MIT`, `LICENSE-APACHE`, `license = "MIT OR Apache-2.0"` in `Cargo.toml`, and a
   README section: code under either licence; `content/` and images all rights reserved.

### Not in scope

Styling, grouping by track on the page, HTMX, islands, bht-grid-oracle and llm.asm, the 404 page design, deploy.

### Tests

- Content: 5 systems in the order alarmi, synthpass, vikendica, rusttask, dxf-workbench; tracks as decided.
- Every metric has a non-empty `source`; every decision index appears exactly once in its body.
- Routes: `/projects` 200 and lists 5 links; each `/projects/{slug}` 200, contains its title and one ADR
  heading per decision; `/projects/nope` 404; `/healthz` and `/` unchanged.

### Done when

- `cargo test` and `cargo clippy --all-targets -- -D warnings` pass.
- `npx -y wrangler@4 dev` on the laptop serves `/projects` and all 5 case studies.
- The gzipped wasm size is recorded here next to the Stage 1 figure (106 KB).
- The owner has read the 5 pages, the 4 ported ones against the live Astro pages, and
  [content-audit.md](content-audit.md).

### Result (2026-12-06, awaiting owner review)

- Measured: wasm 398 KB, **127 KB gzipped** (release, wasm-opt; KB = 1024 bytes as for Stage 1); Stage 1
  was 342 KB / 106 KB. The first Stage 2 pass with four case studies measured 390 KB / 124 KB.
- `cargo test` 11/11 and `clippy --all-targets -D warnings` clean, in the Linux workspace and on the laptop.
  `wrangler dev` on the laptop: `/`, `/healthz`, `/projects`, the 5 case studies 200, `/projects/nope` 404.
- `build.rs` rejects, each tried by hand: duplicate `order`, empty `source`, a decision marker twice, missing
  or out of range, an unknown `status`, an unknown field, a missing `track`, an unknown `track`.
- alarmi production figures from an owner-run query, 2026-12-06: [sources/alarmi-2026-12-06.md](sources/alarmi-2026-12-06.md).
  DXF stays as it is by owner decision.

## Stage 3: layout and Tailwind

Draft, to be confirmed by the owner at the start of the session. Reference: the Astro site at
`$PROJECTS_ROOT\rusmirskopljak.com` (`src/styles/global.css`, `src/layouts/Console.astro`,
`src/components/`, `src/pages/`), live at https://rusmir-portfolio.iot-pages.workers.dev.

### Decide first (owner)

1. **CSS build.** Tailwind v4 standalone CLI, pinned. Where it runs: (a) in the wrangler `[build] command`
   before `worker-build`, writing a file the Worker serves; (b) from `build.rs`, which then needs the CLI on
   every machine and in CI; (c) generated and committed. The CLI is a new tool and needs approval.
2. **Static files.** The two variable fonts (Inter, JetBrains Mono; both SIL OFL 1.1) and the CSS: Workers
   static assets (`[assets]` in `wrangler.toml`, served before the Worker) or bytes compiled into the wasm.
   Fonts compiled in would grow the wasm by their size.
3. **Pages in scope.** Astro has `/`, `/systems/{slug}`, `/about`, `/estate`, `/practice`, `/demo/noc`.
   Stage 3 as written covers `/`, `/projects`, `/projects/{slug}`. `/about`, `/estate` and `/practice` have
   no stage yet; the header nav links to them.
4. **Looks for the new values.** A colour for `development` in the status badge (Astro has production green,
   released rust, prototype ember) and how the three tracks are headed on `/` and `/projects`.
5. **Metric sources.** Astro hides a metric's `source` in a `title` tooltip; the Stage 2 table shows it.

### Scope (once the above is settled)

1. Port the "Oxidized" theme tokens from `global.css` (`@theme`: iron, surface, slate, edge, rust, patina,
   ember, signal-green, red, oxide, ink, muted, faint; mono and sans fonts) and the base styles
   (focus ring, selection, `prose-console`, reduced motion).
2. `base.html` becomes the Console layout: skip link, sticky header with the wordmark and nav, footer, meta
   title and description per page. Canonical and OG tags stay for Stage 6.
3. Askama includes or macros for StatusBadge, MetricCard and DecisionBlock, matching the Astro markup and
   classes. No `style` attributes: Stage 6 adds a CSP without `unsafe-inline`.
4. `/` gets the Astro home layout with the five systems; `/projects` lists them grouped by track, in `order`
   within a track; `/projects/{slug}` matches `systems/[...slug].astro`.
5. The site says 13 years (the Astro hero says "Fourteen years"; not carried over).

### Not in scope

HTMX and filtering (Stage 4), islands (Stage 5), CSP and other headers, OG, sitemap (Stage 6), deploy.

### Done when

- Each page side by side with its Astro counterpart at 360 px and 1280 px wide, screenshots in the review.
- `cargo test` and `clippy -D warnings` pass; templates still render without the CSS.
- CSS and font bytes recorded; wasm size recorded next to Stage 2's.
- `wrangler dev` on the laptop serves the styled pages.

## Stage 5: islands and demos

Demo list decided by the owner on 2026-12-06; the build details are settled when Stage 5 starts. Each demo
is a small island on the case-study page it belongs to, loaded when it scrolls into view.

| Demo | Page | What | Notes |
|---|---|---|---|
| Live MRZ parse | home, SynthPass | The `mrz-wasm` build parses a typed or pasted MRZ in the browser | Same crate as SynthPass; 263 KB, 112 KB gzipped at `66402de`. Astro reference: `MrzTerminal.tsx` |
| MRZ letter flip | SynthPass | Change one character of a sample MRZ and watch the check digits and the verdict change | Same wasm, no extra bytes beyond the UI |
| MRZ Transcription Review | SynthPass | The owner's artifact (claude.ai `9WbBhtfGXCF9E7ojQS3yo9`): hand-transcribed MRZ of checksum-failed specimens with the parser's verdicts | Shows document images and names. Publish an image only with the official specimen source it came from, linked; otherwise use `synthpass-gen` specimens |
| MRZ Coverage Map | SynthPass | The owner's artifact `FQhUfbmBQmXhc6WSkngFTk` | |
| OCR-B Cell Bench | SynthPass | The owner's artifact `H1Evfwg7k5aay5HqG3xRGw` | Embeds an OCR-B font under SIL OFL 1.1; keep its notice |
| Typed API paths | alarmi | Code excerpts: a `wire.rs` reply struct, the TypeScript type `ts-rs` generates from it (about 300 files in `web/src/gen`), and the typed client call; with a static mockup of the screen it feeds | alarmi is private: the excerpts are published by owner decision. Use RFC 5737 addresses in anything shown |
| NOC demo, overcount simulation | alarmi | Astro's `/demo/noc` and `StreamSim`, synthetic data | Astro reference: `src/pages/demo/noc.astro`, `src/data/noc-demo.json` |
| Ingestion spine, latency chart | alarmi, SynthPass | Static diagram and chart from Astro (`IngestionSpine.astro`, `LatencyChart.astro`) | No script needed |
| Skeleton recording | rusttask | A short screen recording of the Slint and egui skeletons, beside code excerpts | Not a web build: the collector reads Windows processes. Video with a poster frame, loaded on demand |
| CAD viewer | DXF Agent Workbench | Astro's `CadCanvas`: the genset GLB in three.js, imported lazily | As it is; no new measurement run |

Constraints for all demos:

- Nothing loads from a third-party host: the three artifacts load IBM Plex from Google Fonts, which is replaced
  by self-hosted files or the site's fonts.
- No `style` attributes and no inline scripts without a hash: Stage 6 sets a CSP without `unsafe-inline`.
- Bytes recorded per demo; first-load JS stays within a budget set at the start of the stage (Astro checked
  60 KB with `scripts/check-budget.mjs`).
