+++
title = "SynthPass"
tagline = "Identity-document intelligence that never leaves the machine it runs on."
order = 2
role = "Architect and sole engineer"
period = "2025 — present"
status = "released"
track = "backend"
domain = "Document intelligence · local inference"
repo = "https://github.com/ruledicaprio/SynthPass"
stack = ["Rust", "WebAssembly", "ocrs / rten", "llama.cpp", "Axum", "ICAO 9303"]

[[metrics]]
label = "MRZ parse"
value = "~20 µs"
note = "Median in-browser, WASM, 5,000 iterations."
source = "crates/mrz-wasm (measured)"

[[metrics]]
label = "Formats"
value = "TD1 · TD2 · TD3 · MRV-A · MRV-B"
note = "All five ICAO 9303 machine-readable layouts."
source = "crates/mrz/src/lib.rs"

[[metrics]]
label = "Core crate deps"
value = "0"
note = "serde and zeroize are both optional features."
source = "crates/mrz/Cargo.toml"

[[metrics]]
label = "Workspace"
value = "15 crates"
note = "Parser, image prep, OCR, LLM, generator, layout, benchmark, server, CLI."
source = "Cargo.toml"

[[metrics]]
label = "Network calls"
value = "none"
note = "No telemetry, no model download, no phone-home."
source = "README.md"

[[decisions]]
title = "Deterministic first, model second — and never the other way round"
context = "A language model can read a smudged MRZ that a strict parser rejects. It can also invent a plausible passport number that was never on the page, and be entirely confident about it. For identity documents, a confident wrong answer is the worst possible failure."
options = ["Send the document image to a vision-language model and parse its output", "Run OCR, then have an LLM interpret the raw tokens", "Parse deterministically, verify by checksum, and use the model only where the checksum says something is already wrong"]
decision = "Tier 1 is a zero-dependency parser that extracts the MRZ and verifies ICAO 9303 check digits arithmetically. If the check digits pass, the answer is correct by construction and no model is consulted. Only when verification fails do raw OCR tokens go to a local quantized Qwen 2.5, constrained to a strict JSON schema, as a repair stage."
tradeoff = "Documents whose MRZ is too damaged for Tier 1 pay a slow inference pass, and the repair stage is the one place where output is not arithmetically guaranteed. The upside is that the fast path is also the trustworthy path: the common case is verified maths, not model confidence."
verification = "A closed-loop harness — synthpass-gen renders seed-deterministic documents with exact ground truth, synthpass-bench replays them under controlled degradation and reports per-field character error rate."

[[decisions]]
title = "Keep the parser free of dependencies so it can go anywhere"
context = "The MRZ parser needed to run in three places: a native CLI, a server, and a browser. Anything it pulls in has to compile to wasm32 and survive an air-gapped build."
options = ["One crate with the conveniences — serde, chrono, error libraries — always on", "Separate native and wasm implementations", "A core crate with zero required dependencies and everything else behind feature flags"]
decision = "crates/mrz has no mandatory dependencies at all — serde and zeroize are optional features, and the crate is deliberately clock-free so date handling cannot vary by target. The WASM binding never enables zeroize. The browser build, which now also carries the image preprocessing, is a 263 KB .wasm (112 KB gzipped) with no JS shim beyond wasm-bindgen's."
tradeoff = "Some ergonomics are hand-rolled that a dependency would have supplied, and the century-pivot logic for two-digit years needs its own guard because there is no clock to ask. That guard is a CI check, not a comment."
verification = "Published to crates.io with a documented semver policy; property tests via proptest; scripts/check-century-pivot.sh runs in CI."

[[decisions]]
title = "Make the ICAO spec a citable artifact, not folklore"
context = "The parser's doc comments cite Doc 9303 down to part and section — 'part 3 §4.9: 7-3-1 repeating weights'. Those citations pointed nowhere. The nearest thing to a reference was a crate README, which is a consumer primer rather than a specification."
options = ["Keep citing the published PDFs informally", "Summarize the relevant rules in the code comments and move on", "Bring all thirteen parts in as a repaired, cross-linked, indexed source of truth under knowledge/"]
decision = "knowledge/docs9303/ became the spec root: extraction damage repaired, three incompatible table styles reconciled, cross-references made real links, and an index tying spec sections back to the code that implements them."
tradeoff = "A meaningful amount of work that ships no feature, and a tree that must be kept in step with the standard. It pays for itself the moment a check-digit rule is questioned — the answer is a link, not an argument."
verification = "ADR-0003; citations in checksum.rs and mrz_reader.rs resolve to indexed sections."

[[decisions]]
title = "Break the linear-milestone rule exactly once, in writing"
context = "The roadmap committed to strictly sequential milestones — a rule written against a real failure mode, a project that starts five things and finishes none, and one that had held for five milestones. Milestone 6 turned out to contain milestone 7's work without the interface to hang it on."
options = ["Honour the rule and build four MRZ formats plus a barcode decoder onto a hardcoded two-tier branch", "Quietly reorder and say nothing", "Reorder deliberately, and record why this case earns the exception"]
decision = "Build the provider model first, then the formats that plug into it. The ADR states the rule, states the two facts that override it here, and is explicit that the exception is granted once rather than the rule being abandoned."
tradeoff = "A precedent for reordering exists now, which is exactly the risk the original rule guarded against. Writing down why it applied here is the mitigation: the next reorder has to clear the same bar in public."
verification = "ADR-0002, status Accepted."
+++

Passports and ID cards are the wrong kind of data to send to somebody else's
computer. SynthPass reads them — OCR, field extraction, checksum validation —
entirely on the machine it runs on, with no network path out. It also generates
synthetic specimens, which is what makes it testable: every generated document
ships with an exact JSON ground truth beside it.

The parser at the centre of it is running in your browser at the top of this
site. That is not a demo reimplementation; it is the same crate, compiled to
WebAssembly.

## The decisions that shaped it

<!-- decision:1 -->

### What that decision costs, measured

The argument above is only worth making if the deterministic path is genuinely
cheap. It is — by about four orders of magnitude. This is a run over 50 real
specimens, not generated ones.

<!-- island:latency-chart -->


<!-- decision:2 -->

<!-- decision:3 -->

<!-- decision:4 -->

## Why generate documents at all

Benchmarking an extraction pipeline needs labelled data, and labelled identity
documents are precisely what one cannot collect. So the workspace generates them:
`synthpass-gen` renders watermarked synthetic passports and ID cards from a seed,
deterministically, with an exact JSON sidecar. `synthpass-bench` then replays those
through the pipeline under controlled degradation and reports per-field character
error rate and hit rate — where "hit" means a checksum-valid record whose document
number matches ground truth, not merely that something was returned.

That closed loop is the reason the accuracy claims here have numbers attached at
all, and it is why the benchmark methodology is written down before the results.

## What I would revisit

The repair stage is a single model call against a strict schema. It works, but it
is the least principled part of the system — the boundary between "the parser
failed and a model might help" and "this image is not a document" is currently a
threshold rather than a decision the system can explain. Vision-language support
is deliberately still unbuilt: ADR-0005 does the paper half of establishing
whether the binding can drive a multimodal model at all, so the eventual spike
starts from a verified answer instead of optimism.
