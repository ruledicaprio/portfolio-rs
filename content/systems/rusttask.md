+++
title = "rusttask"
tagline = "A lean task manager for Windows 11, measured before its UI is chosen."
order = 4
role = "Architect and sole engineer"
period = "2026 — present"
status = "development"
track = "tooling"
domain = "Systems programming · Windows internals"
repo = "https://github.com/ruledicaprio/rusttask"
stack = ["Rust", "windows-sys", "NT native API", "Slint", "egui"]

[[metrics]]
label = "Process-list refresh"
value = "1.75 ms"
note = "p50, ~267 processes, own NT collector; sysinfo 8.89 ms, ToolHelp32 7.29 ms."
source = "docs/measurements/2026-12-02-process-list.md"

[[metrics]]
label = "Full tick at 1 Hz"
value = "0.29 %"
note = "Of one core, p50 2,857 µs CPU per tick with 257 processes; 0.20 % on a quiet machine."
source = "docs/measurements/2026-12-02-process-list-1hz.md"

[[metrics]]
label = "Data-layer dependencies"
value = "1"
note = "windows-sys, pinned, default features off, one transitive crate; sysinfo only as a benchmark comparator."
source = "docs/decisions.md"

[[metrics]]
label = "UI skeletons"
value = "8.1 MB / 3.5 MB"
note = "Slint and egui release binaries; their memory footprint is not measured yet."
source = "docs/measurements/2026-12-03-stage-2-skeletons.md"

[[decisions]]
title = "One NT call per tick instead of a cross-platform crate"
context = "The app stays resident from logon and refreshes every second, so its own cost is the product. The usual crate, sysinfo, takes a ToolHelp32 snapshot and then about three calls per process, and holds a handle for each."
options = ["Use sysinfo and trim what it refreshes", "Use the documented ToolHelp32 API directly", "Read everything from one NtQuerySystemInformation buffer behind a platform trait"]
decision = "A hand-written collector: one NtQuerySystemInformation call per tick, decoded by walking NextEntryOffset, behind a platform trait that keeps a later Linux port open. sysinfo stays in the tree only as a dev-dependency to benchmark against."
tradeoff = "The full process structure is not in windows-sys; its layout is transcribed from phnt (MIT, credited in NOTICE), and Microsoft documents the call as one that may change. That is maintenance a crate would otherwise carry."
verification = "Three runs of 2,000 samples each on one machine: p50 1.75 ms for the NT collector against 8.89 ms for sysinfo and 7.29 ms for ToolHelp32. Not elevated, the two baselines read memory for about 58 % of processes; the NT collector reads it for all of them."

[[decisions]]
title = "Build two UI skeletons and measure them before choosing"
context = "Working set and private bytes matter as much as CPU for an app that never closes. The published figures for Rust GUI toolkits on Windows are scattered and inconsistent, and none of them supports ranking one toolkit above another."
options = ["Pick egui, the common choice", "Pick Slint with its software renderer", "Build both with the same data, rows and window behaviour, measure, then choose"]
decision = "Two skeletons, Slint on its software renderer and egui on OpenGL, share the collector, the window glue and 300 table rows. The owner picks the stack at a decision gate after a measurement run in three states: visible, occluded and minimized."
tradeoff = "One of the two skeletons is thrown away, and Slint's royalty-free licence asks for attribution in any distributed build. The known asymmetries between the builds are written down so the comparison is not read as fairer than it is."
verification = "Stage 2 checks: both paint about 60 times a minute when idle and never while minimized; release binaries 8,141,824 and 3,478,528 bytes. The footprint run is the next stage and has not been done."

[[decisions]]
title = "Every dependency approved one by one"
context = "The code is MIT OR Apache-2.0 with crates.io kept open as a path, and a resident app pays for every crate it links."
options = ["Take dependencies as needed", "Vendor or fork what is needed", "Approve each crate first, pin it exactly, turn its default features off"]
decision = "Each dependency needs the owner's approval before it enters, is pinned with = and has its default features off. No git dependencies and no vendored forks. No code under GPL- or AGPL-only licences is read or copied."
tradeoff = "Slower than adding crates freely, and the benchmark harness is hand-written because neither criterion nor divan reports p99."
verification = "The approved crates, their features and licences are listed in docs/decisions.md; sysinfo's 19 transitive crates stay out of the app binary."
+++

rusttask is a task manager for Windows 11 cut down to two tabs, Processes and
Performance, with its own CPU and memory as the main requirement. It is meant to
start at logon and stay resident, so every millisecond and megabyte it spends is
spent all day.

It is built in stages, and each stage ends with a measurement or a decision on
record. The data layer is done and benchmarked. Two UI skeletons exist side by
side. No footprint figure has been measured yet, and the UI stack is not chosen.

## The decisions that shaped it

<!-- decision:1 -->

<!-- decision:2 -->

<!-- decision:3 -->

## Where it stands

The collector reads processes, cores, memory, network and disks. At one tick per
second it costs about 0.29 % of one core on a busy desktop, and `GetIfTable2`,
the network read, is 32–42 % of that tick. That is the first thing to look at
once the window exists.

Next is the measurement run: private bytes, private working set, CPU time over ten
minutes and binary size for each skeleton in each window state. Then the stack
decision, then autostart and the v1 window.

## What is not claimed

Every number above comes from one machine, an Intel Core i5-4570 on Windows 11. The repository keeps a list of claims that have not been checked
yet, so that research notes are not mistaken for findings.
