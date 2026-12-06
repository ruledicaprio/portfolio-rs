# Content audit, 2026-12-06

Every metric and every statement of current state in `content/systems/` checked against the project's
repository at the commit below. Historical passages (the alarmi incident of 22 July 2026, the DXF
`3DFACE` defect) stay as written. The owner reads the five pages before Stage 2 is accepted.

| Project | Repo | Audited at | Last change |
|---|---|---|---|
| alarmi | `ruledicaprio/alarmi` (private) | `29d9e1e`, `main` | 2026-12-05 |
| SynthPass | `ruledicaprio/SynthPass` | `66402de`, `main` | 2026-10-06 |
| Vikendica Meri | `ruledicaprio/vikendica-meri` | `ba5885a`, `origin/main` | 2026-12-05 |
| rusttask | `ruledicaprio/rusttask` | `bbba299`, `main` | 2026-12-03 |
| DXF Agent Workbench | `ruledicaprio/dxf-agent-workbench` | `358d1cd`, `main` | 2026-08-20 |

The laptop clones match these commits, except `vikendica-meri`, whose local `main` is 2 commits behind
`origin/main` (docs only).

## Rule for metrics

A metric's `source` is a path in the project's repository at the audited commit, or
`production database, <date>` for a figure that exists only in production. Those come from an owner-run,
totals-only query whose text and output are in [sources/](sources/).

## alarmi

| Metric | Was | Now | Source |
|---|---|---|---|
| Sites | 769 sites modelled, `docs/DATA_MODEL.md` | 5,804 sites; 25,654 network elements; 1,254 links | production, 2026-12-06 |
| Devices | 300 configured, `config/devices.toml` (no longer tracked) | 475 enabled polled devices, 14 types | production, 2026-12-06 |
| Measurements | | ~148 M (90 days); database 8.77 GB | production, 2026-12-06 |
| Historical corpus | 170,711 events, `events.tsv` (no longer in the repo) | ~247 k episodes (2 y) from ~503 k raw transitions (90 d) | production, 2026-12-06 |
| Alarm sources | | 21 sources; 19 classes plus `UNCLASSIFIED`; 5 severities | `crates/normalize/src/types.rs` |
| Poll cadence | 120 s, `config/poller.toml` | unchanged; file is now the `.example` | `config/poller.toml.example` |
| API routes | 78, in the Rust metric's note | 190 behind the access check; 20 reports | `docs/API_ROUTES.md` |
| Rust | ~14.4k LOC, six crates | ~124k code lines (tokei), 15 crates; ~39k TypeScript, ~17k SQL | `crates/` |
| Retention | 90 d / 2 y | unchanged | `db/schema.sql` |

Prose and decisions:

- Stack adds MQTT, Ant Design 6, MapLibre GL.
- Intro: Ignition SCADA over MQTT added to the list of dialects.
- Decision 1: `raw_site` added to the `CanonicalEvent` field list (`types.rs`).
- Decision 2: the rebuild is windowed: every 60 s over 30 minutes, hourly over 24 hours
  (`crates/api/src/main.rs`, `REBUILD_WINDOW`). Trade-off reworded from "full pass".
- Decision 3: one tab holds the `EventSource` and relays over a `BroadcastChannel`; pages read through
  TanStack Query; a lagged subscriber gets a `resync` frame (`crates/api/src/stream.rs`,
  `web/src/live.ts`). The 120 s fallback timer is gone from the text: not found in the code.
- Decision 4: verification now names the release build's static check, `deny.toml`'s OpenSSL ban and the
  rehearsal tier (`docs/deploy/PIPELINE.md`); `docs/MANUAL_DEPLOY.md` moved to `docs/deploy/`.
- "Shape of the system": eight services instead of four; 190 routes; 20 reports; React 18, Ant Design 6,
  MapLibre, TanStack Query instead of "no state library".
- "What I would revisit": the rebuild is windowed now; the alarm dictionary
  (`crates/normalize/src/dictionary.rs`) has started to replace `match` arms.
- Track `backend`. The project is end to end (ingest, transformation, dashboard); presented under backend
  by owner decision.

Production figures: [sources/alarmi-2026-12-06.md](sources/alarmi-2026-12-06.md), query and output. They
replace the owner's November figures (585 Modbus devices, ~71 million measurements), which are not used.
The 823 NetEco sites from the plan document are no longer shown.

## SynthPass

| Metric | Was | Now | Source |
|---|---|---|---|
| Workspace | 12 crates | 15 crates | `Cargo.toml` |
| MRZ parse, formats, core deps, network calls | | unchanged; checked | as before |

- Decision 2: "a 156 KB .wasm" replaced. The browser build now carries the image preprocessing
  (`synthpass-imageprep`). Measured 2026-12-06 at `66402de` with the repo's wasm-opt flags: 263,471 bytes,
  112,010 gzipped, written as 263 KB / 112 KB.
- Checked and unchanged: Qwen 2.5 for Tier 2, ADR-0002, ADR-0003 and ADR-0005 (30 ADRs now), proptest,
  `scripts/check-century-pivot.sh` in CI, `checksum.rs` and `mrz_reader.rs`.
- The MRZ parse time (~20 µs, "crates/mrz-wasm (measured)") was not re-measured.
- Track `backend`.

## Vikendica Meri

| Metric | Was | Now | Source |
|---|---|---|---|
| Database | D1: availability, bookings, iCal export, `wrangler.jsonc` | D1: booking requests, iCal blocks, push subscriptions | `migrations/` |
| Owner alerts | | Web Push, RFC 8291/8292 on Web Crypto, no dependency | `worker/push.js` |
| Origin servers, Admin auth | | unchanged; checked | as before |

- Period `2025` → `2025 — present` (merged pull requests through 2026-12-05).
- `run_worker_first`, `not_found_handling`, `html_handling`, observability and the fail-closed Access check
  match `wrangler.jsonc`.
- Track `product`.

## rusttask

New case study, written from `README.md`, `docs/state.md`, `docs/decisions.md`, `docs/plan.md` and
`docs/measurements/`. Status `development`, track `tooling`. Every figure is from the measurement files;
the page says that no footprint is measured yet and that the UI stack is not chosen.

## DXF Agent Workbench

- Status `released` → `development`, period `2025` → `2025 — present`, by owner decision. The repository
  has no commit after 2026-08-20.
- Track `tooling`.
- Owner decision 2026-12-06: the page stays as it is, figures included ("just a tool"); no new run. For the
  record, three metrics cite `output/meta.json`, a run output not tracked in the repository, and two tracked
  files disagree with the page and with each other:
  `benchmark_results/benchmark.json` (1,996,727 faces, 1,991,425 edges, 118.79 s total) and
  `examples/meta.json` (`FG_Wilson_P_22-6-model.dxf`, 171 MB: 1,996,725 faces, 1,995,544 edges,
  212.55 s). The page says 1,996,727 faces, 1,991,425 edges, 153.7 s.

## Order

1 alarmi, 2 SynthPass, 3 Vikendica Meri, 4 rusttask, 5 DXF Agent Workbench.
