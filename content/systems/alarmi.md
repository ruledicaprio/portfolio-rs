+++
title = "Alarm & Telemetry Platform"
tagline = "Multi-protocol monitoring for a national telecom power estate, deployed air-gapped."
order = 1
role = "Architect and sole engineer"
period = "2023 — present"
status = "production"
track = "backend"
domain = "Industrial telemetry · telecom power infrastructure"
stack = ["Rust", "Tokio", "Axum", "PostgreSQL 16", "TimescaleDB", "Modbus TCP", "SNMP", "MQTT", "TypeScript", "React 18", "Ant Design 6", "MapLibre GL", "Vite"]

[[metrics]]
label = "Sites"
value = "5,804"
note = "In the registry, with 25,654 network elements and 1,254 links."
source = "production database, 2026-12-06"

[[metrics]]
label = "Polled devices"
value = "475"
note = "14 device types: rectifier controllers, gensets, PV, PDUs, cooling."
source = "production database, 2026-12-06"

[[metrics]]
label = "Measurements"
value = "~148 M"
note = "90 days of readings in TimescaleDB; the whole database is 8.77 GB."
source = "production database, 2026-12-06"

[[metrics]]
label = "Alarm episodes"
value = "~247 k"
note = "Two years of raise→clear intervals, from ~503 k raw transitions kept 90 days."
source = "production database, 2026-12-06"

[[metrics]]
label = "Alarm sources"
value = "21"
note = "One CanonicalEvent: 19 alarm classes plus UNCLASSIFIED, 5 severities."
source = "crates/normalize/src/types.rs"

[[metrics]]
label = "Poll cadence"
value = "120 s"
note = "8 concurrent, 3.5 s timeouts, circuit breaker at 3 failures."
source = "config/poller.toml.example"

[[metrics]]
label = "API routes"
value = "190"
note = "Behind a role-based access check; 20 server-side reports stream as CSV."
source = "docs/API_ROUTES.md"

[[metrics]]
label = "Rust"
value = "~124k LOC"
note = "15 crates; plus ~39k lines of TypeScript and ~17k of SQL (tokei, code lines)."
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
decision = "A single CanonicalEvent — time, source, raw_site, site_key, region, alarm_class, severity, transition, raw_alarm, device_ip — produced by a dedicated bht-normalize crate. Postgres enums mirror the Rust enums exactly, so the loader streams straight into COPY. Lines that fail to parse go to fact_event_quarantine with a typed DropReason rather than being dropped."
tradeoff = "Adding a vendor means writing a classifier, not just a table. Classification is lossy by construction: the original vendor text is retained in raw_alarm precisely because the mapping throws information away, and I wanted that recoverable."
verification = "Unit tests per classifier and replay of the historical corpus — but see the incident below: an audit of 69,570 production rows found 26,545 of them classified as UNCLASSIFIED. The quarantine table and the loader's dropped counter record the failures; nobody was reading them. Verification now means auditing the output, not trusting the tests."

[[decisions]]
title = "Split raw transitions from alarm episodes"
context = "Operators ask 'how many outages did this site have last month'. Field equipment answers a different question: it re-raises the same alarm on every heartbeat. Counting raw transitions inflates every number, and the inflation is not uniform across vendors."
options = ["One event table, deduplicate in each query", "Deduplicate at ingest and lose the raw signal", "Two tables — keep the raw stream, derive a separate episode table from it"]
decision = "fact_event holds every raw transition for 90 days. fact_alarm_episode holds deduplicated raise→clear intervals for two years, re-derived by a gaps-and-islands SQL pass every 60 seconds over the last 30 minutes, and every hour over the last 24 hours. The Events page reads the raw table; every count in the product reads episodes."
tradeoff = "Derived state can lag its source by up to a minute, and the rebuild is a periodic windowed re-derivation rather than incremental maintenance. I took the staleness because a wrong count is worse than a slightly old one, and because a rebuildable projection can be corrected by re-running it."
verification = "Episode pairing checked against the historical corpus; both tables are TimescaleDB hypertables with independent retention so the raw stream can expire without touching the derived one."

[[decisions]]
title = "Push, not poll, to the dashboard"
context = "The SPA refreshed on a 30-second interval. With several pages open that is a lot of redundant queries against a database also serving pollers, and the operator still sees stale state for up to 30 seconds."
options = ["Shorten the polling interval", "WebSockets with a message protocol", "Server-Sent Events carrying a change notification, client re-fetches authoritative JSON"]
decision = "One tokio broadcast channel behind /api/stream, wrapped as SSE with a 15-second keep-alive. The frame is a tiny 'something changed' nudge, not the data. In the browser one tab holds the EventSource and passes each nudge to the other tabs over a BroadcastChannel; pages read through a TanStack Query cache, and a nudge re-fetches the affected views over REST."
tradeoff = "Two round trips instead of one on every update. In exchange, REST stays the single authority on what the data is — the stream can never disagree with the API — and the payload is small enough that a slow consumer cannot fall meaningfully behind."
verification = "Both failure modes are deliberately non-fatal: a serialization error drops one frame, and a lagged slow subscriber gets one resync event instead of losing the stream. A reconnect also resyncs every live view, since it misses whatever was sent while the stream was down."

[[decisions]]
title = "Statically linked binaries for an air-gapped target"
context = "Deployment is Rocky Linux 9 in an LXC container on an operator network with no outbound internet, and no realistic prospect of a package-manager-driven update path."
options = ["Dynamically linked binaries plus a documented dependency list", "Containers with a vendored base image", "Static MUSL binaries with no runtime dependencies at all"]
decision = "Every binary links statically against MUSL, which forced a second decision: pure-Rust TLS and crypto throughout — rustls over OpenSSL, the rsa crate for the NetEco handshake — so that nothing reaches for a system library at runtime."
tradeoff = "Larger binaries, longer builds, and a narrower crate selection: any dependency pulling in a C library is disqualified, which occasionally means writing something myself. Worth it for a deploy that is a file copy and a systemd unit."
verification = "The release build checks every binary for static linking; cargo-deny bans openssl, openssl-sys and native-tls (deny.toml). Each release is rehearsed on a restored copy of production data before it reaches Rocky (docs/deploy/PIPELINE.md)."
+++

BH Telecom's power estate is the layer nobody sees until it fails: the rectifiers,
battery strings, diesel gensets, UPS units and solar controllers that keep base
stations alive when the grid does not. I have maintained that equipment for over a
decade. This platform is what happens when the person holding the multimeter also
writes the software.

The estate speaks a dozen dialects. Eaton SC200 and SC300 controllers over Modbus
TCP. Deep Sea and Datakom genset controllers with their own register maps. Huawei
NetEco over a proprietary REST NBI whose login is RSA-OAEP-SHA384. Cisco routers
over SNMP `ENTITY-SENSOR-MIB`. Ignition SCADA over its MQTT broker. Each vendor
has its own idea of what an alarm is, what severity means, and when to tell you.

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

Two binaries carry the core, six more have one job each. `bht-poller` runs
Modbus TCP and SNMP against the field estate on a 120-second cycle with a
per-device circuit breaker. `bht-api` is an Axum server exposing 190 routes behind
a role-based access check, the SSE stream, and twenty server-side reports streamed
as CSV in chunks so that a hundred-thousand-row export costs the browser nothing.
`neteco-poller` speaks Huawei's NBI on separate cadences — topology every six
hours, metrics every five minutes, alarms every two. The others read the Ignition
broker, collect Cacti's router sensors, load and serve the WebGIS map layers, and
probe Ignition's own database.

The dashboard is React 18 with Ant Design 6 and a MapLibre map. Pages read through
a TanStack Query cache that the SSE nudge keeps current, and one browser tab holds
the stream for all the others.

## What I would revisit

The episode rebuild is now windowed — every sixty seconds over the last thirty
minutes, hourly over the last day — but it still re-derives rather than
maintains, and the history of the alarms still open is what dominates each pass.
That is the piece that will need incremental maintenance first as history grows.
The vendor special-casing has started to move out of `match` arms into an alarm
dictionary: one tracked file per controller family, compiled in as the seed, with
class and severity read from the database per event and set by an administrator
from the dashboard. The pattern rules behind it are still code.
