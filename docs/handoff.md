# Handoff — 2026-12-06 (end of Stage 1)

## Read first

1. [plan.md](plan.md): goal, stack, stages, content inventory.
2. [decisions.md](decisions.md): owner decisions, technical decisions, environment findings, dependencies.
3. [stages.md](stages.md): Stage 2 spec, tests and "done when".
4. `CLAUDE.md` in this repo and `$PROJECTS_ROOT\CLAUDE.md` (workspace rules; `portfolio-rs` has an inventory row).

## State

- Repo: `C:\Users\Rusmir\Projects\portfolio-rs` (laptop), branch `main`, identity
  `ruledicaprio <rusmirskopljak@gmail.com>`. GitHub: https://github.com/ruledicaprio/portfolio-rs (public).
- Stage 1 works on the laptop: `npx -y wrangler@4 dev` serves `/` and `/healthz` at http://localhost:8787.
- Source of the content to port: `C:\Users\Rusmir\Projects\rusmirskopljak.com` (Astro, live as Worker
  `rusmir-portfolio` at https://rusmir-portfolio.iot-pages.workers.dev).

## Owner actions outstanding

- [ ] Delete `.cargo/config.toml`, commit Stage 1 and docs, push to `origin main`.
- [ ] Desktop: finish the sccache update (install failed on a locked exe; see decisions.md).
- [ ] alarmi: raise its pinned sccache to >= 0.20 (reminder for the alarmi project).

## Questions for the owner before Stage 2 code

None. Stage 2 dependencies and the licence are approved.

## Next session

Run Stage 2 exactly as specified in [stages.md](stages.md#stage-2-content-layer). Work stays uncommitted for
the owner's review. Verify with `cargo test`, `clippy -D warnings`, and `wrangler dev` on the laptop. If a
build fails under wrangler, read the newest log in
`C:\Users\Rusmir\AppData\Roaming\xdg.config\.wrangler\logs`.

Starter prompt:

> Continue portfolio-rs. Read `docs/handoff.md`, then do Stage 2 from `docs/stages.md`.
