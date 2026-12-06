# Plan

Rust rewrite of the portfolio at rusmirskopljak.com, built for job applications to backend, data and
SCADA/monitoring roles. The site is a backend project in its own right: a reviewer reading `src/` sees
Axum routing, compile-time templates, server-rendered HTMX partials, tests, CI and a deploy.

Where this differs from [decisions.md](decisions.md), that file wins. Stage specs are in
[stages.md](stages.md). The latest session handoff is in [handoff.md](handoff.md).

## Principle

Rewrite the frame, keep the content. The Astro site's case studies (decisions, trade-offs, metrics with a
`source` each), the MRZ WASM demo, the genset 3D view and the NOC demo carry over 1:1.

## Stack

| Layer | Choice |
|---|---|
| Runtime | Cloudflare Workers, Worker `rusmir-portfolio-next`, free tier |
| Server | Axum 0.8 on `worker` 0.9 (`http` + `axum` features), via `workers-rs` |
| Templates | Askama (compile-time checked) |
| Interactivity | HTMX (~14 KB): project filter by domain/stack, in-place expansion, demo panels |
| Content | Markdown with TOML front matter in `content/`, validated and rendered at build time |
| Islands | MRZ WASM (already Rust), three.js genset GLB viewer, NOC StreamSim, kept as small islands |
| CSS | Tailwind standalone CLI, no Node in the serving path |

## Rehearsal and switch

1. Deploy as the second Worker `rusmir-portfolio-next` on workers.dev. The Astro site
   (`rusmir-portfolio`, repo `rusmirskopljak.com`) stays live throughout.
2. Buy rusmirskopljak.com through Cloudflare Registrar (DNS and Workers are already in that account).
3. Attach the domain to the new Worker with one `routes` entry; the old Worker answers with a 301.

## Stages

One stage per prompt. Full specs and status: [stages.md](stages.md).

| Stage | Title |
|---|---|
| 1 | Scaffold: Axum on workers-rs, `/` and `/healthz`, `wrangler dev` |
| 2 | Content layer: schema with `track` and `status`, build-time loader, 5 case studies checked against their repos, `/projects`, `/projects/{slug}` |
| 3 | Layout and Tailwind: port the Astro "Console" look |
| 4 | HTMX: filter projects by track, domain and stack, sort, partials |
| 5 | Islands and demos: MRZ (live parse, letter flip, the three MRZ artifacts), alarmi typed API excerpts and NOC demo, rusttask recording, DXF CAD viewer |
| 6 | CV page with print CSS and PDF, OG tags, sitemap, CSP headers |
| 7 | CI (`cargo test`, `clippy`, size budget) and deploy |
| 8 | New case studies: bht-grid-oracle, llm.asm AVX1 port |

## Content inventory

Order and tracks as decided on 2026-12-06 ([decisions.md](decisions.md#owner-decisions-2026-12-06-stage-2-rework)).

| # | Case study | Track | Status | Source repo | Written from | Stage |
|---|---|---|---|---|---|---|
| 1 | Alarm & Telemetry Platform (alarmi) | backend | production | `ruledicaprio/alarmi` (private) | Astro `alarmi.mdx`, facts refreshed from the repo | 2 |
| 2 | SynthPass | backend | released | `ruledicaprio/SynthPass` (public, `mrz` on crates.io) | Astro `synthpass.mdx`, facts refreshed | 2 |
| 3 | Vikendica Meri | product | production | `ruledicaprio/vikendica-meri` (public) | Astro `vikendica.mdx`, facts refreshed | 2 |
| 4 | rusttask | tooling | development | `ruledicaprio/rusttask` (public) | new; its `docs/` and measurements | 2 |
| 5 | DXF Agent Workbench | tooling | development | `ruledicaprio/dxf-agent-workbench` (public) | Astro `dxf-workbench.mdx` | 2 |
| | bht-grid-oracle / solar-rfp-engine | | | `ruledicaprio/solar-rfp-engine` | new | 8 |
| | llm.asm AVX1 port | | | PR #53 to `alesha-pro/llm.asm` | new; framed as a contribution, not an own project | 8 |

Left out by owner decision: mailbox-digest (for now), ocr-b (must stay private: ISO material), docs-realm and
analiza-zaliha (BH Telecom internal documents), dsh-router, cacti-build, bht-work-pc-rp021 (own tooling).
