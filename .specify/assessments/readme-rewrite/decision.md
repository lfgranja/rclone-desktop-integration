# Decision: Rewrite the README as a lean truthful front door

- **Slug**: readme-rewrite
- **Decided**: 2026-12-14
- **Verdict**: go
- **Artifacts reviewed**: intake.md present · research.md present · problem.md present · concept.md present
- **Concept**: .specify/assessments/readme-rewrite/concept.md@2026-12-14
- **Recommended option**: Lean truthful rewrite (delegate depth to existing docs/specs)

## Scorecard

| Criterion | Rating | Justification |
|---|---|---|
| Problem validity | strong | Current README instructs a legacy GUI and an unusable RC setup while omitting the shipped app — falsity-by-inspection `[EV]` in research C1–C3, multi-primary. |
| Evidence strength | strong | Load-bearing claims C1–C5 are `[EV]` high in primary local/remote sources; NC-1/NC-2 declared non-load-bearing `[NV]` in research, not smuggled into any score. |
| Value vs. inaction | adequate | Inaction leaves false first-read instructions live with zero gate coverage (C4) and an upstream-documented RC-exposure consequence class (C2); magnitude of reader harm itself is `[NV]` (NC-2), hence not `strong`. |
| Feasibility / appetite fit | strong | Option B is `small` appetite with every statement sourceable from existing primaries (C5); depth delegated to rclone.org/specs/releases rather than re-taught. |
| Strategic fit | adequate | Aligns the front door with the repo's evidence discipline and the already-tracked issue #135/T039; deliberately drops the operator's superlative framing (C6), which caps this below `strong`. |
| Risk posture | adequate | Hazards R1–R9 named with wording-class mitigations in concept/non-goals; residual risk = ungated README drift (C4), accepted and bounded by leanness, not eliminated. |

**Latch check (§5, all three required)**: ① Problem validity `strong` ≥ adequate ✓ ② Evidence strength `strong` ≥ adequate ✓ ③ `Recommended option` ≠ none ✓ — `go` eligible. No criterion rests solely on `[NV]`/`[INF]`; no `[NV]`/`[INF]` sustains a `strong`.

## Disposition Matrix

Header per cycle §5 — V/P/D/I in A|M|B (A=Alta, M=Média, B=Baixa). V = operational-local viability (named consumer in the hub/satellite) · P = possibility/feasibility · D = desirability/value (JTBD test) · I = interest/strategic gatekeeper.

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. Option B — lean truthful rewrite, EN-primary default | ADOPT | A | A | A | A | Satisfies all `problem.md` metrics within small appetite; depth delegated to existing primaries. |
| 2. Option A — minimal patch of the two dangerous blocks | ADAPT | A | A | M | M | Viable fallback capturing R1/R6, but leaves identity/omission failures (D1/D11) — adopt only if review appetite collapses. |
| 3. Option C — wiki/docs-site as primary documentation | DEFER | M | M | B | B | Loses the first-read surface (README renders first `[EV]`); revisit only if a docs surface is adopted for other reasons. |
| 4. Do nothing (Option D baseline) | AVOID | B | A | B | B | Zero cost, but keeps `[EV]`-false instructions live behind zero gate coverage (C1/C2/C4). |
| 5. "Best/perfect README" as the success criterion | REJECT | B | B | B | B | Unfalsifiable framing refuted by GitHub Docs/makeareadme primaries (C6); replaced by falsifiable metrics. |
| 6. Teaching `python gui/main.py` as a run path | REJECT | B | B | B | B | Legacy Tier D GUI, out of gate scope; its presence as instruction is divergence D7. |
| 7. Bare `rclone mount … --rc` instruction without authenticated-loopback requirement | REJECT | B | B | B | B | Cannot bring the shipped app up (C2) and pushes readers toward exposure workarounds (R1). |
| 8. Presenting union-`[NV]` items (Dolphin GUI load, cloud, Android SAF…) as verified | REJECT | B | B | B | B | Directly violates the evidence discipline (constitution `:76`); frontier enumerated in research NC-3. |
| 9. Hardcoding the current version as a standing badge/pin | AVOID | M | A | B | M | Goes stale at the next 3-site bump (fit-local #7); qualify "in this revision" or link releases instead. |
| 10. PT-BR-primary or twin bilingual README maintained in parallel | DEFER | M | M | M | M | Convention is `[NV]` (NC-1); confirm language at specify entry — not a concept blocker (see divergence note). |
| 11. Screenshot/GIF/demo-media production for the README | DEFER | M | M | B | B | Suggestion in template literature, not consensus (prior-art P4); `[NV]` assets would also need `[EV]` capture. |
| 12. Checksum/signature verification instructions for `.deb`/`.rpm` invented in the README | REJECT | B | B | B | B | No primary supports it for this product (prior-art `[MT]`); point to release process instead of fabricating steps. |

Counts: 12 items · ADOPT 1 · ADAPT 1 · DEFER 3 · AVOID 2 · REJECT 5. The ≥8-items rule is satisfied with non-zero DEFER/AVOID/REJECT — no rubber stamp.

**Divergence note (1 line, per §5)**: Items 3/10/11 DEFER are sub-scopes deferred past specify entry (notably the NC-1 language confirmation, item 10); the selected disposition (item 1, ADOPT) aligns with the general `go` verdict under the default mapping — no silent divergence.

## Verdict & Rationale

`go` — to specification, for Option B only as reframed by the evidence. The problem is `[EV]`-real (the README today routes readers to the wrong product generation with an unusable and potentially unsafe setup path, behind zero gate coverage), the basis for a truthful rewrite exists today in primary sources, and a lean delegated-depth concept fits a small appetite. What is *not* approved: the superlative framing (item 5, REJECT), any legacy-GUI teaching (item 6), any bare-`--rc` instruction (item 7), and any promotion of `[NV]` items (item 8). NC-1 (language) and NC-2 (observed demand) remain `[NV]` carried into specify as stated assumptions/open questions — they do not block specification because the verdict rests on C1–C5, not on them.

Operator translation check: *viabilidade* (operational-local, consumer named: repo readers/contributors in §problem) = fits hub/satellite ✓ · *possibilidade* ≈ Feasibility `strong` ✓ · *desejabilidade* ≈ Value anchored in observed file-level behavior (instructions that cannot produce the product), not in declared wish ✓ · *interesse* gates Strategic fit only and does not compensate evidence ✓.

## If needs-clarification

- Not applicable — verdict is `go`. Carried-forward `[NV]` items (NC-1 language default, NC-2 demand) are listed under Handoff as assumptions/open questions for specify to confirm, per concept.md `Assumptions to Validate`.

## If go — Handoff to `/speckit.specify`

- **Problem**: First-read README routes readers to a legacy GUI and an unusable RC setup while omitting the shipped Tauri app and its published installers (`problem.md` statement).
- **Chosen approach**: concept.md Option B — lean truthful rewrite delegating depth to rclone.org/specs/releases.
- **In scope / out of scope**: In — README content only, falsifiable accuracy/install/`[NV]`-frontier criteria. Out — code behavior, wiki/site, twin translations, media production, invented checksum steps, any `[NV]` promotion.
- **Success metrics**: the four metrics in `problem.md` (install-path completeness; legacy-instruction absence; `[NV]`-promotion absence; link integrity).
- **Carried-forward open questions**: NC-1 language/audience default (EN-primary assumption to confirm at specify entry); NC-2 demand `[NV]` (no metric depends on it); re-check version/targets and the `[NV]` frontier at specify time; fresh-reader walk of the new README.

*This verdict authorizes offering specify. Executing specify requires a fresh operator trigger citing this file's `Verdict: go` (R1) — this assess stops here by contract.*
