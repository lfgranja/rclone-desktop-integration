# Source: e2e-warm-server

Read-only inspection (2026-12-22).

- `apps/desktop/playwright.config.ts:8-13`: `webServer.command = 'npm run dev -- --port 4173 --host 127.0.0.1'`, `url`, `reuseExistingServer: true`, **no `timeout`** → the 60 s default applies. `npm run dev` is plain `vite dev` (`package.json:11`); the app is a static SPA (adapter-static, `fallback: 'index.html'`).
- **What times out**: Playwright waiting for the webServer URL. With `reuseExistingServer`, a warm server is reused instantly; otherwise Playwright boots `vite dev` and waits ≤60 s. Cold Vite pays SvelteKit sync/transform + Tailwind v4 + esbuild pre-bundling; under host load the wait exceeds 60 s (recorded in several validation evidence files and `STATE.md`). CI is an idle dedicated runner with the same config, so it passes - hence "remote CI is authoritative".
- **Available fixes**: (1) raise `webServer.timeout` (one line, same command as CI, removes the flake not the dependency); (2) build first and serve `vite preview` (removes the dependency but changes what the gate exercises - SDD-worthy); (3) dedicated `dev:e2e` script (isolation only); (4) Playwright `retries` do **not** help (a webServer readiness timeout aborts before any test).
- **Smallest / most faithful to CI**: option 1. **Recommended**: document only for now (already in `AGENTS.md:70`); a small follow-up can apply option 1 safely; option 2 goes through the funnel because it changes the gate semantics and must handle the squatter trap in the same spec.
