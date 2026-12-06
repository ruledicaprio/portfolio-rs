+++
title = "DXF Agent Workbench"
tagline = "Orthographic projections of million-face engineering meshes, as a pure function."
order = 5
role = "Architect and sole engineer"
period = "2025 — present"
status = "development"
track = "tooling"
domain = "CAD geometry · engineering drawings"
repo = "https://github.com/ruledicaprio/dxf-agent-workbench"
stack = ["Python 3.9+", "trimesh", "numpy", "ezdxf", "matplotlib", "OpenCV", "MCP"]

[[metrics]]
label = "Mesh size"
value = "1,996,727 faces"
note = "As reported by the unfixed loader. Exactly 998,366 are real triangles — see the note on 3DFACE splitting below."
source = "output/meta.json"

[[metrics]]
label = "Full run"
value = "153.7 s"
note = "Three views at 3200 px, end to end."
source = "output/meta.json"

[[metrics]]
label = "Per view"
value = "~18 s"
note = "19.8 s top, 17.8 s front, 17.9 s right."
source = "benchmark_results/benchmark.json"

[[metrics]]
label = "Edges rendered"
value = "1,991,425"
note = "Unique topological edges, not per-face."
source = "output/meta.json"

[[decisions]]
title = "Never mutate the source model"
context = "The input is an engineering asset of record. Rendering needs the mesh centred and scaled to fit a frame; the drawing needs true dimensions in millimetres. Those two requirements pull in opposite directions."
options = ["Normalize the mesh in place and convert back when dimensions are needed", "Render in model coordinates and let the frame be whatever it is", "Treat normalization as render-only state and keep the metric model untouched"]
decision = "Centring and scaling apply to the render pass alone. The original centre, extents, max dimension, applied scale and resulting bounds are all recorded in meta.json, so the transform is reversible and auditable. Source DXF and DWG files are never written to."
tradeoff = "Every consumer of an output has to consult meta.json to get back to engineering units — the pictures alone are not dimensionally meaningful. That is the correct trade: a drawing that silently lies about scale is worse than one that makes you look up the factor."
verification = "Recorded as a hard constraint in CLAUDE.md; the normalization block is emitted on every run."

[[decisions]]
title = "Extract unique edges, not per-face edges"
context = "A two-million-face mesh has roughly six million face edges, most of them drawn twice. Rendering all of them is slow and produces a muddier image than rendering each once."
options = ["Render every face edge and accept the cost", "Decimate the mesh first, losing detail", "Deduplicate to unique topological edges before projecting"]
decision = "Unique-edge extraction ahead of projection, with a configurable cap and seed-fixed random subsampling above it so that a run against the same model is reproducible."
tradeoff = "Deduplication itself costs time and memory on a mesh this size, and subsampling above the cap means very dense models render a representative subset rather than everything. Fixing the seed makes that subset stable across runs, which matters more than it being complete."
verification = "benchmark_results/benchmark.json records 1,991,425 edges from 1,996,727 faces — near one-to-one, which is what a well-formed closed mesh should give."

[[decisions]]
title = "One code path for CLI, JSON and agent"
context = "The tool is driven three ways: by a person at a terminal, by a script consuming JSON, and by an AI agent over MCP. Three entry points is three opportunities for behaviour to diverge."
options = ["Let each entry point do what suits it", "Share helpers but let each own its orchestration", "One run_pipeline() that all three call, with presentation as the only difference"]
decision = "run_pipeline() is the single implementation. The MCP tool and --json emit the same result object; the only distinction is that in JSON mode stdout carries exactly one object and all progress logging goes to stderr, so the output stays parseable in both modes."
tradeoff = "The shared signature has to satisfy the union of three callers' needs, which makes it broader than any one of them requires. Cheap next to the alternative of an agent and a human getting different answers from the same tool."
verification = "Stated as a rule in AGENTS.md; both surfaces return PipelineResult.to_dict()."
+++

Generator sets arrive as CAD models measured in hundreds of megabytes. What an
engineering document actually needs is four clean orthographic views. Doing that
by hand, per model, is the kind of task that quietly consumes an afternoon and
introduces a transcription error.

This tool does it as a pure function of geometry: load the mesh, extract its
unique edges, project along each axis, render. Two million faces in about two and
a half minutes.

<!-- island:cad-canvas -->

## The decisions that shaped it

<!-- decision:1 -->

<!-- decision:2 -->

<!-- decision:3 -->

## A defect found while building this page

Exporting the model for the 3D viewer above surfaced something the offline
pipeline had been quietly tolerating. A DXF `3DFACE` carries four corners; when
the face is a triangle, the fourth repeats the third. The loader splits every
entity into two triangles regardless, so each triangular face produces one real
triangle and one zero-area partner.

On this model that is **998,361 degenerate faces out of 1,996,727** — almost
exactly half. Re-parsing the source to write the fix showed why the ratio is so
clean: all 998,366 `3DFACE` entities in it are triangular, without a single
genuine quad among them. The renderer has been drawing a million zero-area
triangles, and the headline face count is roughly double the true geometry. It
never produced a wrong picture, which is why it went unnoticed; it just did
twice the work to get there, and quadric decimation refuses to collapse anything
at all until those faces are removed.

The root cause is a one-line test. The loader asked whether the fourth corner
repeated the *first*; the DXF R12 convention is that it repeats the *third*. So
the check almost never fired, and every triangular face took the quad path.

Fixed upstream in [dxf-agent-workbench#1](https://github.com/ruledicaprio/dxf-agent-workbench/pull/1),
with the first tests in that repository — against the old code the corpus case
fails with `50 of 100 faces have zero area`, which is the production symptom
reproduced in a fixture.

## Honest limits

The README claims PNG and SVG output; only PNG and DXF exist — the SVG writer was
never built, and the documentation is ahead of the code. There is no GLTF export
either. The `simplify/` module contains empty stubs, and the local-brain
experiment under `agent/` is disconnected from the pipeline; both are flagged as
such in `AGENTS.md` rather than being presented as features.

I would rather say that here than have someone discover it in the repository.
