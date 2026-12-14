# Concept: Truthful front door for the shipped product

- **Slug**: readme-rewrite
- **Created**: 2026-12-14
- **Recommended option**: Lean truthful rewrite (delegate depth to existing docs/specs)

## Options

### Option A — Minimal patch of the two dangerous blocks (smallest viable)
- **Sketch**: Keep the current README shape, but replace only the legacy-GUI run instructions and the bare `--rc` mount instruction with pointers to the real installers and the authenticated-loopback requirement; fix the contributing filename; drop the selective-sync/automatic-offload claims. A reader still meets an "extensions collection" identity and no panel/env overview.
- **Appetite**: small
- **Trade-offs**: Wins — removes the two Alta-severity instruction hazards (research R1/R6) at minimum review cost; least new drift surface. Sacrifices — leaves the identity/omission divergences (research D1/D11) in place: the real app, its mandatory env, and its installers remain undiscoverable as a coherent story. Kills it: if read as "fixed" while first-read identity stays wrong, the problem recurs at the next reader.
- **Rabbit holes**: patch creep — each omission fixed ad hoc grows into Option B without B's falsifiable criteria.

### Option B — Lean truthful rewrite (delegate depth to existing docs/specs)
- **Sketch**: Rewrite the README from scratch as a short front door following the documented GitHub core (what it is, why useful, how to start, where to get help, who maintains — research prior-art P1): shipped-app identity in 1–3 lines, installers with exact formats for this revision, mandatory setup named (credential-root env, authenticated loopback), feature list limited to `[EV]` shipped capabilities with gated/`[NV]` items qualified or omitted, links to `CONTRIBUTING.md`/`LICENSE`/releases and to rclone.org for upstream depth. No legacy-GUI path, no superlatives, no hardcoded version promise beyond a qualified "current release" pointer.
- **Appetite**: small
- **Trade-offs**: Wins — fixes all D1–D11 divergences including identity and omissions; stays lean per observed mature pattern (C1–C3 delegate depth), minimizing drift surface (research R9). Sacrifices — more review surface than A; every sentence must pass the `[NV]`-frontier checklist (research NC-3), and language/audience (NC-1) must be settled as a stated default. Kills it: a rewrite that re-teaches upstream rclone operation instead of linking to it, or that promotes any union-`[NV]` item — both are named non-goals to be checked in specify/validate.
- **Rabbit holes**: bilingual duplication (two READMEs to keep in sync — no gate exists, research C4); screenshot/GIF production (suggestion, not consensus — prior-art P4); documenting dev/mock mode for end users; checksum/signature instructions for `.deb`/`.rpm` that no primary source supports for this product.

### Option C — Docs-site/Wiki as primary documentation, README as pointer
- **Sketch**: Put the full explanation in a Wiki or Pages site and reduce the README to a short pointer. Readers land on the README first (GitHub renders it as the first item `[EV]`), so the pointer must still carry identity + install path to work at all.
- **Appetite**: medium
- **Trade-offs**: Wins — depth lives where it can grow without bloating the front door. Sacrifices — first-read still depends on the pointer README containing the same truthful minimum as B; adds a second surface to maintain with no gate; Wiki indexing has its own conditions (500+ stars gate observed in research). Kills it: as a *substitute* for fixing the README it fails the first-read test (research C1/C2 unchanged for anyone who stops at the pointer).
- **Rabbit holes**: building a site to avoid writing ~200 truthful lines; split-brain between Wiki and specs (ADRs already own rationale).

### Option D — Do nothing (baseline)
- **Sketch**: Leave the current 40-line README untouched.
- **Appetite**: small (zero)
- **Trade-offs**: Wins — zero work, zero new surface. Sacrifices — live false instructions remain the first-read path (research C1/C2/C4) indefinitely. Kills it: nothing kills D except accepting the cost of inaction stated in `problem.md`.

## Recommendation

Option B. Rationale tied to goals/metrics in `problem.md`: A (smallest viable, considered) removes the two instruction hazards but leaves the identity and omission failures that make the real product undiscoverable from its own front door — the success metrics on install-path completeness and `[NV]`-promotion would still fail on framing alone. C fails the first-read test as a substitute and costs more appetite for no truth gain. D leaves `[EV]`-false instructions live. B is the only option that satisfies all four success metrics while staying inside a small appetite by delegating depth to existing primaries (rclone.org, specs, releases) instead of re-teaching them here.

## Out of Scope (for the recommended option)

- Any product/code behavior change; overlay/broker/installer changes.
- A wiki, docs site, or translated-edition program (a PT-BR summary, if the operator chooses it at specify, is a stated assumption below — not a second maintained README by default).
- Screenshots/GIF/demo media production.
- Checksum/signature verification instructions for `.deb`/`.rpm` beyond what primaries support for this product.
- Presenting macOS/Windows/Android, cloud remotes, or Dolphin-GUI-load as shipped/verified.

## Assumptions to Validate

- **Language/audience default (NC-1, `[NV]`)**: specify proceeds with EN-primary (repo precedent: AGENTS.md/specs/README are EN) and treats any PT-BR element as an operator decision to confirm at specify entry — if the operator instead mandates PT-BR-primary, B's appetite and review surface change and this concept must be revisited (shape).
- **Install-path truth at write time**: the published installers and mandatory-env requirement at specify time still match research C2/C5 (re-check `tauri.conf.json` version/targets and the release asset list at that date; do not hardcode a stale version).
- **`[NV]` frontier re-check**: the union WT∪HEAD list (research NC-3) is re-read at specify time; if the dirty `AGENTS.md` is committed/reconciled meanwhile, wording follows the reconciled list, never a promotion by inference.
- **Reader test**: one fresh reader (or a scripted checklist walk) following only the new README reaches the documented preconditions — validates the "install/run path completeness" metric that file inspection alone cannot prove.
