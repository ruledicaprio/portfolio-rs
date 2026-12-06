+++
title = "Alarm & Telemetry Platform"
tagline = "Multi-protocol monitoring for a national telecom power estate, deployed air-gapped."
order = 1
role = "Architect and sole engineer"
period = "2023 — present"
status = "production"
domain = "Industrial telemetry · telecom power infrastructure"
stack = ["Rust", "Tokio", "Axum", "PostgreSQL 16", "TimescaleDB", "Modbus TCP", "SNMP", "TypeScript", "React 18", "Vite"]

[[metrics]]
label = "Sites modelled"
value = "769"
note = "Seeded into dim_site from the operator's site register."
source = "docs/DATA_MODEL.md"

[[metrics]]
label = "Devices configured"
value = "300"
note = "Rectifiers, gensets, UPS, PV controllers, routers."
source = "config/devices.toml"

[[metrics]]
label = "Poll cadence"
value = "120 s"
note = "8 concurrent, 3.5 s timeouts, circuit breaker at 3 failures."
source = "config/poller.toml"

[[metrics]]
label = "Historical corpus"
value = "170,711 events"
note = "Real alarm transitions used to validate normalization."
source = "events.tsv"

[[metrics]]
label = "Rust"
value = "~14.4k LOC"
note = "Six crates, 78 API routes."
source = "crates/"

[[metrics]]
label = "Retention"
value = "90 d / 2 y"
note = "Raw transitions vs. deduplicated episodes."
source = "db/schema.sql"

[[decisions]]
title = "Normalize at ingest, into one canonical event"
context = "Six-plus vendor protocols, each with its own alarm vocabulary, severity scale and site naming. Downstream — dashboards, reports, counts — every consumer would otherwise need to know all of them."
options = ["Store each vendor payload in its own table and reconcile at query time", "Store raw JSON and normalize in the dashboard", "Translate to one CanonicalEvent at the edge of the system, quarantine what will not translate"]
decision = "A single CanonicalEvent — time, source, site_key, region, alarm_class, severity, transition, raw_alarm, device_ip — produced by a dedicated bht-normalize crate. Postgres enums mirror the Rust enums exactly, so the loader streams straight into COPY. Lines that fail to parse go to fact_event_quarantine with a typed DropReason rather than being dropped."
tradeoff = "Adding a vendor means writing a classifier, not just a table. Classification is lossy by construction: the original vendor text is retained in raw_alarm precisely because the mapping throws information away, and I wanted that recoverable."
verification = "Unit tests per classifier and replay of the historical corpus — but see the incident below: an audit of 69,570 production rows found 26,545 of them classified as UNCLASSIFIED. The quarantine table and the loader's dropped counter record the failures; nobody was reading them. Verification now means auditing the output, not trusting the tests."

[[decisions]]
title = "Split raw transitions from alarm episodes"
context = "Operators ask 'how many outages did this site have last month'. Field equipment answers a different question: it re-raises the same alarm on every heartbeat. Counting raw transitions inflates every number, and the inflation is not uniform across vendors."
options = ["One event table, deduplicate in each query", "Deduplicate at ingest and lose the raw signal", "Two tables — keep the raw stream, derive a separate episode table from it"]
decision = "fact_event holds every raw transition for 90 days. fact_alarm_episode holds deduplicated raise→clear intervals for two years, rebuilt every 60 seconds by a gaps-and-islands SQL pass. The Events page reads the raw table; every count in the product reads episodes."
tradeoff = "Derived state can lag its source by up to a minute, and the rebuild is a periodic full pass rather than incremental maintenance. I took the staleness because a wrong count is worse than a slightly old one, and because a rebuildable projection can be corrected by re-running it."
verification = "Episode pairing checked against the historical corpus; both tables are TimescaleDB hypertables with independent retention so the raw stream can expire without touching the derived one."

[[decisions]]
title = "Push, not poll, to the dashboard"
context = "The SPA refreshed on a 30-second interval. With several pages open that is a lot of redundant queries against a database also serving pollers, and the operator still sees stale state for up to 30 seconds."
options = ["Shorten the polling interval", "WebSockets with a message protocol", "Server-Sent Events carrying a change notification, client re-fetches authoritative JSON"]
decision = "One tokio broadcast channel behind /api/stream, wrapped as SSE with a 15-second keep-alive. The frame is a tiny 'something changed' nudge, not the data. The client keeps one shared EventSource fanned out to every subscriber and re-fetches over REST when nudged."
tradeoff = "Two round trips instead of one on every update. In exchange, REST stays the single authority on what the data is — the stream can never disagree with the API — and the payload is small enough that a slow consumer cannot fall meaningfully behind."
verification = "Both failure modes are deliberately non-fatal: a serialization error drops one frame, and a lagged slow subscriber skips to current rather than killing the stream. A 120-second fallback timer covers a silently dead connection."

[[decisions]]
title = "Statically linked binaries for an air-gapped target"
context = "Deployment is Rocky Linux 9 in an LXC container on an operator network with no outbound internet, and no realistic prospect of a package-manager-driven update path."
options = ["Dynamically linked binaries plus a documented dependency list", "Containers with a vendored base image", "Static MUSL binaries with no runtime dependencies at all"]
decision = "Every binary links statically against MUSL, which forced a second decision: pure-Rust TLS and crypto throughout — rustls over OpenSSL, the rsa crate for the NetEco handshake — so that nothing reaches for a system library at runtime."
tradeoff = "Larger binaries, longer builds, and a narrower crate selection: any dependency pulling in a C library is disqualified, which occasionally means writing something myself. Worth it for a deploy that is a file copy and a systemd unit."
verification = "Builds run in CI against the MUSL target; the deployment runbook in docs/MANUAL_DEPLOY.md is executed on an isolated host."
+++

BH Telecom's power estate is the layer nobody sees until it fails: the rectifiers,
battery strings, diesel gensets, UPS units and solar controllers that keep base
stations alive when the grid does not. I have maintained that equipment for over a
decade. This platform is what happens when the person holding the multimeter also
writes the software.

The estate speaks a dozen dialects. Eaton SC200 and SC300 controllers over Modbus
TCP. Deep Sea and Datakom genset controllers with their own register maps. Huawei
NetEco over a proprietary REST NBI whose login is RSA-OAEP-SHA384. Cisco routers
over SNMP `ENTITY-SENSOR-MIB`. Each vendor has its own idea of what an alarm is,
what severity means, and when to tell you.

<!-- island:ingestion-spine -->

## The decisions that shaped it

<!-- decision:1 -->

<!-- decision:2 -->

<!-- decision:3 -->

<!-- decision:4 -->

## The overcount, demonstrated

<!-- island:stream-sim -->

There is a fuller reconstruction of the operations dashboard at
[/demo/noc](/demo/noc) — a reporting month across the estate, the long tail of
sites that produce most of the downtime, and regional breakdowns. The data there
is synthetic for the same reason it is here.

## An incident worth reading: the silent 94%

On 22 July 2026 an operator reported that one alarm type had stopped appearing.
Not an outage — no crash, no alert, no error rate. The dashboard was simply
showing less than it should have been, and had been for as long as the code had
existed.

There was a seven-day, 69,570-row export of normalized events sitting in `logs/`,
so the hypotheses got tested against production data rather than argued about:

| Finding | Count |
| --- | --- |
| Rows classified `UNCLASSIFIED` | **26,545** (61 distinct strings) |
| …of which empty `raw_alarm` | **25,006** |
| Ignition transitions that parsed | 828 raise / 884 clear |
| Ignition transitions that did not | **~25,055** |

Three defects, two of them visible in two lines of code:

**The ingest loop ate records.** It iterated `body.lines()`, but the upstream feed
sometimes concatenated records onto one physical line. That arrived as a single
record with 11–17 fields instead of 6, so the timestamp field became
`"19:07:14 IgnitionSCADA"`, chrono rejected it, and the entire line died —
taking every co-located record with it. Into a `dropped` counter nobody was
watching.

**One CSV column was doing two jobs.** `sev: f[4]` and `status: f[4]`. Harmless
for a raise, where `critical` is both a severity and a raise signal. Fatal for a
clear: `norm_severity("cleared")` matched no token and fell through to
`_ => Severity::Major`. Every cleared Ignition alarm the system had ever
processed reported a **fabricated severity**. It is visible in the first twelve
lines of the export — the same site raising `critical` and clearing `major`.

**Invisible characters survived `trim()`.** Rust's `str::trim` strips NBSP, but
not U+200B, not a mid-string U+FEFF, not U+00AD — and `\s+` does not match NBSP
at all. The same logical alarm became two strings and two separate series.

All three were fixed and deployed the same evening. The record splitter now reads
its system names from the same `const` the dispatcher does, so adding a source
cannot leave the splitter behind.

### The defect that was deliberately not fixed

The audit also found mojibake — `Kvar ispravlja..a`, a double-decoded byte
arriving from upstream. It would have been easy to pattern-match and repair in
the parser. It was left alone on purpose: a mojibake fixer is a guessing machine,
and Bosnian alarm text contains real diacritics it would eventually guess wrong
on. It got a code comment naming the exact string, and an entry in the open-items
list.

It is still there in the post-deploy log, exactly as predicted. Correcting data
in the wrong layer is worse than carrying a known defect in the right one.

## Shape of the system

Three binaries poll, one serves. `bht-poller` runs Modbus TCP and SNMP against the
field estate on a 120-second cycle with a per-device circuit breaker.
`neteco-poller` speaks Huawei's NBI on separate cadences — topology every six
hours, metrics every five minutes, alarms every two. `bht-api` is an Axum server
exposing 78 routes, the SSE stream, and fourteen server-side CSV reports streamed
in chunks so that a hundred-thousand-row export costs the browser nothing.

The dashboard is React 18 with Ant Design, deliberately without a state library —
the SSE nudge plus a re-fetch is the whole state model, and it fits in a few
hundred lines.

## What I would revisit

The episode rebuild is a full pass every sixty seconds. At the current event
volume that is comfortably fast, but it is the piece that will need incremental
maintenance first as history grows. The normalization layer also carries more
vendor-specific special-casing than I would like; a rules table would be more
honest than a growing `match` arm, at the cost of moving logic out of the type
system.
