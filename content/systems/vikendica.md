+++
title = "Vikendica Meri"
tagline = "A booking site on Cloudflare's edge, with the failure modes chosen deliberately."
order = 3
role = "Architect and sole engineer"
period = "2025 — present"
status = "production"
track = "product"
domain = "Edge computing · zero-trust access"
repo = "https://github.com/ruledicaprio/vikendica-meri"
stack = ["Cloudflare Workers", "D1", "Cloudflare Access", "Three.js", "Vite", "Turnstile"]

[[metrics]]
label = "Origin servers"
value = "0"
note = "Static assets and API on the same Worker."
source = "wrangler.jsonc"

[[metrics]]
label = "Admin auth"
value = "Access JWT"
note = "Validated per request, cookie fallback."
source = "worker/index.js"

[[metrics]]
label = "Database"
value = "D1"
note = "Booking requests, iCal blocks, push subscriptions."
source = "migrations/"

[[metrics]]
label = "Owner alerts"
value = "Web Push"
note = "RFC 8291/8292 on Web Crypto, no dependency; the manager panel installs on a phone."
source = "worker/push.js"

[[decisions]]
title = "Routing config is load-bearing, and says so"
context = "The Worker serves static assets and API routes from one script. The asset router runs first and is configured to answer anything that is not a file with the 404 page — which would swallow every /api/* request before the Worker ever ran."
options = ["Fall back to index.html and route client-side", "Split API onto a second Worker or a subdomain", "Serve a real 404 for unknown paths and explicitly list the paths that must reach the script"]
decision = "not_found_handling is set to the 404 page — this is a content site, not an SPA, and unknown paths must return a real 404 status. run_worker_first then names /api/*, /manager, /manager/* and /calendar.ics as the paths that bypass the asset router. Everything else still hits assets first."
tradeoff = "A new API route that is not added to that list fails in a confusing way — it returns the 404 page with a 404 status rather than an obvious routing error. The mitigation is a comment in the config marking the setting as load-bearing rather than decoration, because the next person to tidy it will otherwise assume it is a default."
verification = "html_handling is pinned rather than left implicit so a future Wrangler default cannot silently change canonical URLs."

[[decisions]]
title = "Fail closed when the security config is missing"
context = "The admin surface is protected by Cloudflare Access. Its team domain and application audience come from the Zero Trust dashboard as plain configuration values — easy to forget on a fresh deploy."
options = ["Default to permissive so a misconfigured deploy still works", "Warn at startup and continue", "Refuse every admin request while the values are unset"]
decision = "The verifier rejects all admin requests unless both values are present, so an unconfigured deploy fails closed rather than exposing the manager."
tradeoff = "A deployment error surfaces as a locked-out admin instead of a warning in a log — noisier, but it fails in the direction that cannot leak anything."
verification = "Access JWT validated per request with a cookie fallback; the two public identifiers live in vars, and the values that are actually secret do not."

[[decisions]]
title = "Observe the paths that fail silently by design"
context = "Two integrations — Turnstile verification and the form notification — are built to degrade quietly rather than break a booking. Quiet degradation is exactly what nobody notices until it has been broken for a month."
options = ["Log errors and read the logs when something is reported", "Add an external monitoring service", "Enable Workers traces at full sampling and rely on the platform"]
decision = "Observability with tracing on, sampling left at the default 100%. No head sampling rate, because at this traffic level a sampled trace of a rare silent failure is worse than no trace at all."
tradeoff = "Full sampling would not survive a traffic increase and would need revisiting. That is a known future edit, not an oversight — and the reasoning is in the config so the next reader knows which way to change it."
verification = "Turnstile now gates the notification endpoint, so only this Worker can call it."
+++

A presentation and booking site for a property on Vlašić — a small system, and a
useful one to point at, because its configuration file is where most of the
architecture actually lives. Static assets, a handful of API routes, an admin
surface behind zero-trust, and an interactive Three.js scene, all on one Worker
with no origin server behind it.

## The decisions that shaped it

<!-- decision:1 -->

<!-- decision:2 -->

<!-- decision:3 -->

## Why it is here

This is the smallest system on the site and the one that most directly matches
what a cloud-architecture conversation tends to cover: edge compute, serverless
SQL, zero-trust identity, IaC-as-config, and a deployment pipeline that is one
command. It is also the clearest example of something I try to do everywhere —
write the reasoning next to the setting, so the configuration explains itself to
whoever reads it next.
