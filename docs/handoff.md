# Handoff — 2026-12-06 (end of Stage 2, rework included)

## Read first

1. [plan.md](plan.md): goal, stack, stages, content inventory with tracks.
2. [decisions.md](decisions.md): owner and technical decisions; the Stage 2 rework table is the newest.
3. [stages.md](stages.md): Stage 2 as built and its result; **Stage 3 draft** with the questions to settle first.
4. [content-audit.md](content-audit.md): every fact checked against its repo, with the audited commits.
5. `CLAUDE.md` in this repo, `$PROJECTS_ROOT\CLAUDE.md` (workspace rules) and `$PROJECTS_ROOT\RUSMIR.md`
   (scope, watchdog, style).

## State

- Repo: `C:\Users\Rusmir\Projects\portfolio-rs` (laptop), identity `ruledicaprio <rusmirskopljak@gmail.com>`.
  GitHub: https://github.com/ruledicaprio/portfolio-rs (public).
- `main`: `fc274e1` Stage 1. Stage 2 is on branch **`stage-2-content-layer`**, two commits: the first pass
  (`c1b6b6d`) and the rework on top of it. No pull request; the owner reviews the branch and merges.
- Stage 2 is **in review, not accepted**. Before starting Stage 3, ask whether it was accepted and merged, and
  branch Stage 3 from wherever Stage 2 ended up (`main` after a merge, else `stage-2-content-layer`).
- Verified at the end of this session, on the laptop: `cargo test` 11/11, `cargo clippy --all-targets -- -D
  warnings` clean, `npx -y wrangler@4 dev` serves `/`, `/healthz`, `/projects` and the 5 case studies, 404 for
  an unknown slug. Wasm 397 KB, 127 KB gzipped.

## What Stage 2 delivers

- `content/systems/{alarmi,synthpass,vikendica,rusttask,dxf-workbench}.md`, TOML front matter, Markdown body,
  `<!-- decision:N -->` and `<!-- island:name -->` markers.
- `build.rs` validates and renders them into `$OUT_DIR/content.rs`; `src/content.rs` holds the types
  (`System`, `Status`, `Track`, `Metric`, `Decision`, `Segment`) and `SYSTEMS` / `system(slug)`.
- Askama templates `base`, `projects`, `project`, `decision`; routes `/projects`, `/projects/{slug}`.
- Licence files and the README licence section.

## Decided this session

- Facts are checked against each project's current repository, not copied from Astro. A metric's `source` is a
  path in that repository; production-only figures wait for a checked-in file.
- Tracks: `backend` (alarmi, SynthPass), `product` (Vikendica Meri), `tooling` (rusttask, DXF Agent Workbench).
- New status `development` ("in development"): rusttask and DXF Agent Workbench.
- rusttask moved from Stage 8 into Stage 2. Order: alarmi, SynthPass, Vikendica Meri, rusttask, DXF.
- Each stage is pushed to `stage-N-<title>` for review; `main` only after the owner accepts.

## Open for the owner

- The 5 pages and [content-audit.md](content-audit.md) are unread. rusttask's prose is new writing.
- DXF: three metrics cite `output/meta.json`, a run output that is not tracked;
  `benchmark_results/benchmark.json` is tracked and says 118.79 s where the page says 153.7 s.
- alarmi: production figures (585 Modbus devices, ~71 M measurements, Ignition 400+ sites, U2020 dry
  contacts on 1,800 sites) are left out for lack of a checked-in source. A generated stats file in the alarmi
  repo would make them citable.
- The alarmi page links to `/demo/noc`, which exists only on the Astro site until Stage 5.

## Stage 3: next session

Settle the five "Decide first" questions in [stages.md](stages.md#stage-3-layout-and-tailwind) with the owner
before writing code: CSS build location, static files (fonts, CSS), pages in scope, looks for `development`
and the tracks, metric sources visible or in a tooltip. Then build, compare side by side with the live Astro
pages at 360 px and 1280 px, and push `stage-3-layout`.

Reference files in `$PROJECTS_ROOT\rusmirskopljak.com`:

| File | What to take |
|---|---|
| `src/styles/global.css` | `@theme` tokens (Oxidized palette, fonts), base styles, `pulse-ring`, reduced motion |
| `src/layouts/Console.astro` | page shell: skip link, header, `main#main`, footer, meta |
| `src/components/Header.astro`, `Footer.astro` | wordmark, nav, footer; the `flex-wrap` note on narrow phones |
| `src/components/ui/StatusBadge.astro`, `MetricCard.astro`, `DecisionBlock.astro` | markup and classes |
| `src/pages/systems/[...slug].astro` | case-study page and its `prose-console` styles |
| `src/pages/index.astro` | home: hero, MRZ terminal island (Stage 5), systems list |
| `astro.config.mjs`, `public/_headers` | inline stylesheet, CSP and headers (Stage 6 reference) |

## Environment and traps

- The laptop shell reached through Desktop Commander is PowerShell 5. A multi-line `git commit -m` breaks
  there; write the message to a file and use `git commit -F <file>`. `git push` writes to stderr, which
  PowerShell shows as `NativeCommandError` even when the push succeeded: read the `old..new` line.
- `core.autocrlf` is `true` on the laptop. Files created by `git apply` land with CRLF; `build.rs` normalises
  CRLF in content files, and git stores LF.
- wrangler 4.171.0 ran the build; wrangler logs: `C:\Users\Rusmir\AppData\Roaming\xdg.config\.wrangler\logs`.
- The source repos are cloned under `$PROJECTS_ROOT`: `alarmi`, `SynthPass`, `vikendica-meri`, `rusttask`,
  `dxf-agent-workbench`, `rusmirskopljak.com`. Read them; do not change them from a portfolio session.
- A cloud clone of this repo is shallow and single-branch: after fetching a stage branch, add its refspec
  (`git config --add remote.origin.fetch '+refs/heads/<branch>:refs/remotes/origin/<branch>'`).

## Outside this repo

- alarmi: raise its pinned sccache to >= 0.20. Tracked in an issue in `ruledicaprio/alarmi`.
- `$PROJECTS_ROOT\CLAUDE.md` inventory row for `portfolio-rs` fixed in `dsh-router` (`194d714`, committed on the
  laptop, not pushed). The live laptop copy had also missed the 2026-11-30 Loop 2 reviewer line; restored.

Starter prompt:

> Continue portfolio-rs. Read `docs/handoff.md`, then settle the Stage 3 questions in `docs/stages.md` with me
> before building.
