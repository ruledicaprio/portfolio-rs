# Handoff — 2026-12-06 (end of Stage 2, rework included)

## Read first

1. [plan.md](plan.md): goal, stack, stages, content inventory with tracks.
2. [decisions.md](decisions.md): owner and technical decisions; the Stage 2 rework table is the newest.
3. [stages.md](stages.md): Stage 2 as built and its result; **Stage 3 draft** with the questions to settle first;
   the Stage 5 demo list.
4. [content-audit.md](content-audit.md): every fact checked against its repo, with the audited commits;
   [sources/](sources/) holds the production query behind alarmi's figures.
5. `CLAUDE.md` in this repo; in `$PROJECTS_ROOT`: `CLAUDE.md` (workspace rules) and the dual-loop protocol it
   points to, `dsh-router\workspace\agent-protocol\DUAL_LOOP.md`; `RUSMIR.md` (scope, watchdog, style).

## Working rules

- One stage per prompt. Scope is exactly what the owner asks; anything else goes through the watchdog in
  `RUSMIR.md`.
- Commits are authored and committed as `ruledicaprio <rusmirskopljak@gmail.com>`, with no AI attribution lines,
  even when a harness reminder asks for them.
- A stage goes to its own branch, `stage-N-<title>`, pushed for review. No pull request unless asked; the owner
  merges to `main` after accepting.
- New crates and new tools (the Tailwind CLI included) need the owner's approval first; approved ones are listed
  in [decisions.md](decisions.md#dependencies).

## State

- Repo: `C:\Users\Rusmir\Projects\portfolio-rs` (laptop), identity `ruledicaprio <rusmirskopljak@gmail.com>`.
  GitHub: https://github.com/ruledicaprio/portfolio-rs (public).
- `main`: `fc274e1` Stage 1. Stage 2 is on branch **`stage-2-content-layer`**: the first pass (`c1b6b6d`),
  the rework, and doc and figure commits on top. No pull request; the owner reviews the branch and merges.
- Stage 2 is **in review, not accepted**. Before starting Stage 3, ask whether it was accepted and merged, and
  branch Stage 3 from wherever Stage 2 ended up (`main` after a merge, else `stage-2-content-layer`).
- Verified at the end of this session, on the laptop: `cargo test` 11/11, `cargo clippy --all-targets -- -D
  warnings` clean, `npx -y wrangler@4 dev` serves `/`, `/healthz`, `/projects` and the 5 case studies, 404 for
  an unknown slug. Wasm 398 KB, 127 KB gzipped. A `wrangler dev` started from Desktop Commander may still be
  listening on port 8787.

## What Stage 2 delivers

- `content/systems/{alarmi,synthpass,vikendica,rusttask,dxf-workbench}.md`, TOML front matter, Markdown body,
  `<!-- decision:N -->` and `<!-- island:name -->` markers.
- `build.rs` validates and renders them into `$OUT_DIR/content.rs`; `src/content.rs` holds the types
  (`System`, `Status`, `Track`, `Metric`, `Decision`, `Segment`) and `SYSTEMS` / `system(slug)`.
- Askama templates `base`, `projects`, `project`, `decision`, unstyled; routes `/projects`, `/projects/{slug}`.
  `/` is still the Stage 1 page (`templates/index.html`, served with `include_str!`) plus a link to `/projects`.
- Licence files and the README licence section.
- Docs: [content-audit.md](content-audit.md), [sources/alarmi-2026-12-06.md](sources/alarmi-2026-12-06.md), the
  Stage 3 draft and the Stage 5 demo list in [stages.md](stages.md).

## Decided this session

- Facts are checked against each project's current repository, not copied from Astro. A metric's `source` is a
  path in that repository, or `production database, <date>` with the owner-run query and its output in
  `docs/sources/` (alarmi: [sources/alarmi-2026-12-06.md](sources/alarmi-2026-12-06.md)).
- Tracks: `backend` (alarmi, SynthPass), `product` (Vikendica Meri), `tooling` (rusttask, DXF Agent Workbench).
- New status `development` ("in development"): rusttask and DXF Agent Workbench.
- rusttask moved from Stage 8 into Stage 2. Order: alarmi, SynthPass, Vikendica Meri, rusttask, DXF.
- Each stage is pushed to `stage-N-<title>` for review; `main` only after the owner accepts.
- DXF Agent Workbench stays as it is: no new measurement run.
- Stage 4 filters by track as well as domain and stack.
- Stage 5 demo list: MRZ live parse and letter flip, the three MRZ artifacts, alarmi typed API paths as code
  excerpts with a mockup, the NOC demo, a rusttask screen recording, the DXF CAD viewer
  ([stages.md](stages.md#stage-5-islands-and-demos)).

## Open for the owner

- The 5 pages and [content-audit.md](content-audit.md) are unread. rusttask's prose is new writing, and
  alarmi's metrics now come from the 2026-12-06 production query.
- The alarmi page links to `/demo/noc`, which exists only on the Astro site until Stage 5.
- MRZ Transcription Review shows document images with names: for Stage 5, each image needs the official
  specimen source it came from, or a synthetic replacement. The three MRZ artifacts load IBM Plex from Google
  Fonts; Stage 5 replaces that.

## Stage 3: next session

Settle the five "Decide first" questions in [stages.md](stages.md#stage-3-layout-and-tailwind) with the owner
before writing code: CSS build location, static files (fonts, CSS), pages in scope, looks for `development`
and the tracks, metric sources visible or in a tooltip. Then build, compare side by side with the live Astro
site, https://rusmir-portfolio.iot-pages.workers.dev, at 360 px and 1280 px, and push `stage-3-layout`.

Reference files in `$PROJECTS_ROOT\rusmirskopljak.com`:

| File | What to take |
|---|---|
| `src/styles/global.css` | `@theme` tokens (Oxidized palette, fonts), base styles, `pulse-ring`, reduced motion |
| `src/layouts/Console.astro` | page shell: skip link, header, `main#main`, footer, meta |
| `src/components/Header.astro`, `Footer.astro` | wordmark, nav, footer; the `flex-wrap` note on narrow phones |
| `src/components/ui/StatusBadge.astro`, `MetricCard.astro`, `DecisionBlock.astro` | markup and classes; StatusBadge has no `development` yet |
| `src/pages/systems/[...slug].astro` | case-study page and its `prose-console` styles |
| `src/pages/index.astro` | home: hero, MRZ terminal island (Stage 5), systems list |
| `package.json` | the fonts: `@fontsource-variable/inter` and `@fontsource-variable/jetbrains-mono` (SIL OFL 1.1) |
| `astro.config.mjs`, `public/_headers` | inline stylesheet, CSP and headers (Stage 6 reference) |

## Environment and traps

- The laptop shell reached through Desktop Commander is PowerShell 5. A multi-line `git commit -m` breaks
  there; write the message to a file and use `git commit -F <file>`. `git push` writes to stderr, which
  PowerShell shows as `NativeCommandError` even when the push succeeded: read the `old..new` line.
- `core.autocrlf` is `true` on the laptop. Files written by `git apply` or checkout land with CRLF; `build.rs`
  normalises CRLF in content files, and git stores LF. To move a patch from a cloud workspace onto the CRLF
  working tree, `git apply --cached <patch>` then `git checkout -- .`; a plain `git apply` fails on the line
  endings.
- A running `wrangler dev` kept serving the old content after `content/` changed. Restart it after editing
  content.
- wrangler 4.171.0 ran the build; wrangler logs: `C:\Users\Rusmir\AppData\Roaming\xdg.config\.wrangler\logs`.
- The source repos are cloned under `$PROJECTS_ROOT`: `alarmi` (private), `SynthPass`, `vikendica-meri`,
  `rusttask`, `dxf-agent-workbench`, `rusmirskopljak.com`. Read them; do not change them from a portfolio
  session.
- A cloud clone of this repo is shallow and single-branch: after fetching a stage branch, add its refspec
  (`git config --add remote.origin.fetch '+refs/heads/<branch>:refs/remotes/origin/<branch>'`).
- This file is mirrored in the claude.ai Project as `claude/portfolio-rs-handoff.md`; update both.

## Outside this repo

- alarmi: raise its pinned sccache to >= 0.20. Tracked in an issue in `ruledicaprio/alarmi`.
- `$PROJECTS_ROOT\CLAUDE.md` inventory row for `portfolio-rs` fixed in `dsh-router` (`194d714`, committed on the
  laptop; the owner pushes it). The live laptop copy had also missed the 2026-11-30 Loop 2 reviewer line;
  restored.

Starter prompt:

> Continue portfolio-rs. Read `docs/handoff.md`, then settle the Stage 3 questions in `docs/stages.md` with me
> before building.
