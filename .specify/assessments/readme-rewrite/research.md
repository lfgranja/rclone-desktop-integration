# Idea Research: Rewriting the outdated README.md from scratch

- **Slug**: readme-rewrite
- **Created**: 2026-12-14
- **Evidence confidence (overall)**: high — for the load-bearing claims (C1–C5 below, all `[EV]` in primary local/remote sources read 2026-12-14); demand-side sub-confidence is low (see Users & Demand) and explicitly non-load-bearing.

## Decisive question and stopping criterion

**Question**: *What evidence separates `go` from `kill`/`needs-clarification` for deciding whether this repo's README should be rewritten from scratch (to be specified later)?* — i.e., is the current README materially false/unsafe as the first-read front door of the shipped product, is there a truthful rewrite sourceable from primary evidence within a sane appetite, and is there a better alternative (patch-only, wiki, do-nothing) that dominates?

**Stopping criterion**: saturation — stop when 2 new sources stop changing any claim disposition, or when remaining unknowns are `[NV]` and non-load-bearing. Reached: all 6 axes returned; the last two (prior-art, concorrentes) changed no load-bearing disposition (they refined shape options only).

## Axis layer (ASSESS layer over the template lenses)

6 axes (ceiling respected), 1 subagent each, each writing only its `sources/<axis>.md`; synthesis, verification and signature are the orchestrator's. Subagent recommendations were treated as data, not verdicts.

| Axis | Decisive question | Responsible (session) | Output |
|---|---|---|---|
| capacidades-reais | What does the shipped product really do, and where does the current README diverge (line-by-line)? | subagent `ses_d892ffafaffeHn2PX5L9qEJQgX` | `sources/capacidades-reais.md` |
| licenca-manutencao-saude | Which license/health facts may a README cite without fabrication? | subagent `ses_d892ffadfffevVHJXfYTVRCfnm` | `sources/licenca-manutencao-saude.md` |
| fit-local-restricoes | Which local constraints bind any new README, and where is each written? | subagent `ses_d892ffad2ffeIlJDmAQc2XHb3o` | `sources/fit-local-restricoes.md` |
| adversarial-seguranca | What can a badly written README break (unsafe instructions, superlatives, `[NV]` decontextualization)? | subagent `ses_d892ffad0ffe5CHXAsI7AGYC0y` | `sources/adversarial-seguranca.md` |
| prior-art | What is documented consensus (vs opinion) for mature comparable READMEs? | background subagent (deep-research, 2026-12-14; pointer in its return message) | `sources/prior-art.md` |
| concorrentes-substitutos | What substitutes exist for the README's documentation function and the described product function — including doing nothing? | background subagent (deep-research, 2026-12-14; pointer in its return message) | `sources/concorrentes-substitutos.md` |

**Seals used** (defined per §2 of the cycle prompt): `[EV]` verified in the accessed primary source · `[EV-mirror]` republication of the same origin via mirror/raw · `[MT]` automatic translation/absent material · `[NV]` not verified/inaccessible · `[INF]` agent synthesis-inference. Mirror/`[MT]` never count as a 2nd independent source. Every load-bearing claim below has ≥2 independent primaries or is explicitly downgraded.

### NC destinations (single destination each, per §1/§2 — no NC may vanish)

| NC | Destination in this research | Basis |
|---|---|---|
| NC-1 (language/audience of a new README) | **Remains `[NV]`** — carried to define as Open Question. Partial evidence: GitHub Docs core topics are language-agnostic `[EV]`; comparable READMEs observed in EN `[EV-mirror]`; no primary source found for a PT-BR/bilingual README convention `[NV]` (prior-art axis). Non-load-bearing for the verdict: the repo's own operative docs (AGENTS.md, specs) are EN-primary `[EV]`, so an EN-primary default is sourceable in specify; the audience *harm* variant would be load-bearing but is not the claim used. |
| NC-2 (observed reader harm / demand signal) | **Remains `[NV]`, named non-load-bearing risk** — "if false (i.e., no reader was ever harmed), C1's *harm* framing falls, but C1's *falsity* (README instructs a legacy GUI and an insufficient `--rc` setup) stands on file inspection alone." Internal tracking exists (issue #135/T039 open since 2026-11-29 `[EV]` via `gh`, orchestrator-verified), but that is an internal todo, not observed user harm; no analytics/feedback survey was found. |
| NC-3 (which claims are `[NV]` today) | **Answered with source** — the `[NV]` frontier is compiled in `sources/capacidades-reais.md` §(NV-list) and `sources/fit-local-restricoes.md` (WT list at `AGENTS.md:104` + HEAD list + constitution `:56,76`). Reconciled by the orchestrator: WT (dirty, pre-existing, not this cycle's edit) updates the list and the verified-release line to `v0.0.9-alpha`; remote `gh` observation 2026-12-14 independently confirms releases through `v0.0.9-alpha` with `.deb`+`.rpm` assets `[EV]`. For README wording the conservative **union WT∪HEAD** of `[NV]` items is adopted. |

## Claims register (load-bearing only — counterfactual test applied)

| ID | Claim | Seal / confidence | Destination |
|---|---|---|---|
| C1 | The current README materially misdescribes the shipped product: it presents the legacy Python/GTK GUI (`python gui/main.py`, Tier D) as the GUI to run, omits the Tauri app entirely, and its install section is `[WIP]` although `.deb`+`.rpm` releases exist. | `[EV]` high — `README.md:14-25` vs `AGENTS.md:5`, `tauri.conf.json:4,28-31`, `CHANGELOG.md:17,25`, GitHub release API (orchestrator-observed 2026-12-14) | Sustains problem validity |
| C2 | Following the current README cannot bring the shipped product up: the app requires authenticated loopback RC with `RCLONE_CREDENTIAL_ROOT` (mandatory env), while the README teaches a bare `rclone mount … --rc` with no auth/endpoint; and the app mounts/unmounts remotes itself via RC, so the manual mount is not the universal prerequisite as written. | `[EV]` high — `main.rs:33-47,55-56`, `AGENTS.md:45`, `https://rclone.org/rc/` (upstream: RC access ≈ shell access; auth recommended) | Sustains problem validity + risk |
| C3 | README feature claims "Selective Sync GUI" and "Automatically offload files to the cloud" do not exist in the shipped product: selective-sync has 0 hits in shipped source paths searched; on-demand/cache belong to rclone VFS, and spec 006 FR-010 explicitly puts pin/evict out of scope. | `[EV]` high (absence search scoped to HEAD `797b4d9`, paths named in axis) + `[EV]` `specs/006…/spec.md:79` | Sustains problem validity; kills C3-wording in any rewrite |
| C4 | No local gate covers README content (`verify.sh`/`docs_gates.sh` contain zero `README` mentions; the 4 docs-gate scripts do not cite it), so a false README is not caught by the repo gate. | `[EV]` high — grep zero hits (two axes independently + orchestrator) | Sustains cost-of-inaction; shapes mitigation (short, stable commands only) |
| C5 | A truthful, sourceable rewrite basis exists today: shipped capabilities, installers, env requirements and the `[NV]` frontier are all traceable to primary repo/remote sources (specs 005–007, `tauri.conf.json`, `release.yml`, release runs through `49394309588`). | `[EV]` high — multiple axes, cross-confirmed by orchestrator `gh` checks | Sustains feasibility/appetite |
| C6 | "The BEST / PERFECT README" as a success criterion is refuted as framed: GitHub Docs defines no mandatory format/sections, and makeareadme.com explicitly denies a standard format. Any rewrite must use falsifiable criteria instead (accuracy vs sources, install path works, no `[NV]` promoted). | `[EV]` high — `docs.github.com` about-readmes; `makeareadme.com` FAQ (prior-art axis) | Kills the superlative framing; replaced in define |
| C7 | Demand-side harm (readers misled, support load) is unmeasured. | `[NV]` low | Named risk only (NC-2); **not** used to sustain any score above the NC ceiling |
| C8 | PT-BR/bilingual README convention exists as documented practice. | `[NV]` | NC-1 remains open; EN-primary default sourceable from repo precedent |

Refutation propagation check: C1/C2/C3 are factual file-vs-product comparisons — no dependency chain runs through C7/C8, so their `[NV]` status does not cascade into the problem statement. C6's refutation kills only the superlative *framing*, not the rewrite itself.

## Users & Demand

- The README is the first item a repo visitor sees, with auto-generated TOC from headings — placement makes errors here first-read errors, not footnotes — [source: https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-readmes] (confidence: high, cited).
- Internal demand signal: issue #135 "T039: Completar README.md (instalação, limitações de overlay/Android e seleção ADAPT de contrato)…" is OPEN since 2026-11-29 (orchestrator `gh issue view`, 2026-12-14) — [source: github.com/lfgranja/rclone-desktop-integration/issues/135] (confidence: high for existence; **low** as user-demand evidence — it is an internal task, counted as prior-art/tracking, not reader harm).
- Observed reader harm, analytics, or support tickets attributable to the current README: ASSUMPTION-free finding is "none found in searched surfaces" — **[NV]** (NC-2). Stated want (operator: "rewritten from scratch") is distinguished from observed behavior: no observed-behavior source was located. (confidence: low)

## Prior Art

- Internal: the Python/GTK GUI the README describes is legacy Tier D (ADR 0004/0007), explicitly out of `verify.sh` scope — the README documents the wrong product generation — [source: `AGENTS.md:5`; `docs/adr/0007-desvios-da-stack.md`] (confidence: high, cited).
- Internal tracking: issue #135/T039 (above) already scoped a README completion (install, overlay/Android limitations, contract selection) — a prior attempt/task that anticipated exactly the `[NV]`-frontier problem. It remains open; the shipped product has since moved to `v0.0.9-alpha` with `.deb`+`.rpm`, so T039's framing is itself partially stale. (confidence: high)
- External consensus (documented, not taste): GitHub Docs' 5 typical topics — what it does, why useful, how to start, where to get help, who maintains — with no mandatory order/format; makeareadme denies a standard format; Tauri/rclone primaries show the install standard is *exact per-distro/package-manager command + post-install verification where the ecosystem provides it* — [source: `sources/prior-art.md` P1/P4/P5/P7] (confidence: high).
- Comparable mature READMEs (rclone/rclone, tauri-apps/tauri) are lean and delegate install/usage depth to docs sites, linking `CONTRIBUTING.md` and `LICENSE` — observed pattern, not a written rule — [source: `sources/prior-art.md` C1–C3] (confidence: medium, cited `[EV-mirror]`).

## Market & Context

- Documentation substitutes evaluated (axis concorrentes §2–3): rclone.org official docs (mount/VFS/RC/`rclone gui`) cover upstream operation deeply but not *this* product's panels/broker/installers; a 1-line README, Wiki, Discussions, Releases page, or GitHub Pages each lose the first-read install path or the product identity — [source: `sources/concorrentes-substitutos.md`] (confidence: high for coverage facts; market size/users `[NV]` — never asserted).
- Product substitutes exist for the *function* (e.g. official `rclone/rclone-ui` GUI under the rclone org, RcloneBrowserNG), but none substitutes *this repo's* front door: a substitute's existence does not make this repo's README redundant, because the README's job is to describe this product (VFS Observatory panels, ephemeral projection + broker, `.deb`/`.rpm`) — [source: `sources/concorrentes-substitutos.md` SP-1…SP-7] (confidence: high for existence/license/activity snapshots 2026-12-14; adoption `[NV]`).
- Cost of doing nothing: the current false instructions remain the first-read path (C1/C2), with the `--rc`-nu consequence class documented upstream (RC ≈ shell access when exposed) — [source: https://rclone.org/rc/] (confidence: high, cited).

## Data & Constraints

- Version/release facts (citable without fabrication): `0.0.9-alpha` prerelease, `.deb` amd64 + `.rpm` x86_64 on tag `v0.0.9-alpha` (2026-12-14T21:18:17Z), per-format gate in `release.yml`, version read from `tauri.conf.json` — [source: `sources/licenca-manutencao-saude.md` C-VER/C-RELW/R-REL] (confidence: high).
- License facts (separate, no legal conclusion): this repo AGPL-3.0 (`LICENSE:1-4`, gh SPDX), upstream rclone MIT (`COPYING`, ©2012 Nick Craig-Wood) — compatibility `[NV]`, not asserted anywhere — [source: `sources/licenca-manutencao-saude.md` R-LIC-1…3] (confidence: high).
- Hard local constraints binding any rewrite (25-row table with `path:lines` in `sources/fit-local-restricoes.md`): authority hierarchy (README below constitution/spec/code-config); `RCLONE_CREDENTIAL_ROOT` mandatory; loopback-only RC client; secrets never in examples; mock mode labelled non-production; version hardcoded in README goes stale at next bump (3 sync sites); shipped = Linux `.deb`/`.rpm` only (macOS/Windows/Android are spec intent, `[NV]`/deferred); `verify.sh` does not cover the Tauri crate or Dolphin. (confidence: high, cited)
- `[NV]` frontier (NC-3, union WT∪HEAD): fork-contract vs real daemon in the product app; real Tauri/WebKitGTK window (CI smoke only); Dolphin GUI load on arbitrary Qt/KF (library probes Fedora 44/45 pass); cloud-remote scenarios; Android SAF (deferred); real authenticated RC in product runtime (HEAD wording); Nautilus emblem drawing (historical `[NV]`); universal distro install of the assets. Lab FUSE (cycle 148) is lab evidence, not product-runtime E2E. (confidence: high, cited)

## Evidence Against the Idea

- **Minimal patch may dominate full rewrite**: the two dangerous blocks are localized (`README.md:20-31`); replacing only those captures most of the risk without importing a new long surface of driftable claims (adversarial axis, Evidence Against #1) — [source: `sources/adversarial-seguranca.md`] (confidence: medium-high, `[INF]`-flagged where inferential). This is carried into shape as the smallest-viable option; it does not refute the problem (C1–C3 stand), it contests the *scope* of the remedy.
- **No gate will catch a bad rewrite**: README has zero gate coverage today (C4); a longer, more authoritative-looking README increases the temptation to trust prose over code/config, inverting the repo's stated hierarchy — [source: `AGENTS.md:5`] (confidence: high).
- **Demand is `[NV]`**: NC-2 — no observed reader harm was found; internal issue #135 is tracking, not demand proof (C7). If the assess rested on claimed user harm, this would cap evidence at `weak`; it rests instead on falsity-by-inspection (C1–C3) — declared here so the decide does not smuggle C7 in.
- **Superlative framing is unfalsifiable**: "best/perfect" is refuted as a criterion (C6) — a rewrite judged by it cannot pass or fail honestly.
- **Drift surface**: every command/link/claim added is ungated surface that rots silently (adversarial R9); install one-liners, credential-shaped examples, and non-loopback RC instructions are named hazards (R1/R2/R7/R8) — [source: `sources/adversarial-seguranca.md` R1–R9] (confidence: high for upstream semantics; medium for cascade `[INF]`).

## Gaps & Open Questions

- NC-1 [NEEDS CLARIFICATION: language(s) and primary audience of the new README — EN-primary default is sourceable from repo precedent; PT-BR/bilingual convention `[NV]`] → inherited by define (§3 of cycle), not re-decided there.
- NC-2 [NEEDS CLARIFICATION: observed reader harm / demand signal for the current README] → remains `[NV]`; named non-load-bearing risk (C7). If the operator can point to a feedback surface (issue, chat, analytics), research can be re-run cheaply — revisit stage: research.
- NC-3 closed above (answered with source; union WT∪HEAD adopted).
- WT×HEAD divergence in `AGENTS.md`/`OBJETIVO.md`/`ROADMAP.md` (pre-existing dirty files, not edited by this cycle): the `[NV]` list and verified-release line differ between HEAD (`v0.0.4-alpha`) and WT (`v0.0.9-alpha`). Remote `gh` evidence independently confirms the WT release line; the conservative union was adopted for wording. Reconciliation/commit of those files is outside this assess's write scope.
- Provisional dispositions (format of decide, no re-decision later): full rewrite-from-scratch as literally demanded ("PERFECT") → REJECT-as-framed (C6); truthful rewrite within falsifiable criteria → ADAPT candidate; minimal patch of the two dangerous blocks → ADOPT candidate (smallest viable); do-nothing → AVOID (C1/C2 remain live); wiki-only substitute → DEFER (loses first-read install path, prior-art/C1-pattern evidence).

## Sources

- `sources/capacidades-reais.md` — axis capacidades-reais (repo primaries + rclone.org + GitHub API, 2026-12-14)
- `sources/licenca-manutencao-saude.md` — axis licenca-manutencao-saude (local checks C-* + remote R-* via gh, 2026-12-14)
- `sources/fit-local-restricoes.md` — axis fit-local-restricoes (repo primaries only; WT×HEAD divergence flagged)
- `sources/adversarial-seguranca.md` — axis adversarial-seguranca (rclone.org/rc primary, GitHub Docs, repo traps)
- `sources/prior-art.md` — axis prior-art (GitHub Docs/Blog, Tauri Docs, rclone.org, makeareadme, C1–C3 READMEs `[EV-mirror]`)
- `sources/concorrentes-substitutos.md` — axis concorrentes-substitutos (docs.github.com, rclone.org, GitHub API snapshots, 2026-12-14)
- Orchestrator spot-checks (own hand, 2026-12-14): `gh api repos/lfgranja/rclone-desktop-integration` (license AGPL-3.0, default branch dev, pushed 2026-12-14); `gh api …/releases?per_page=3` (`v0.0.9-alpha` prerelease with `.deb`+`.rpm` assets); `gh search issues README` + `gh issue view 135` (OPEN T039); `grep README scripts/ci/docs_gates.sh verify.sh` → zero hits; `git diff AGENTS.md` (WT×HEAD `[NV]` divergence).
- URL policy: operator allowlisted necessary research URLs for this cycle (intake S-2); all fetches were public http(s) primaries; no private/loopback/metadata/credential-bearing URL was fetched; URLs recorded sanitized above. Hosts include docs.github.com, rclone.org, raw.githubusercontent.com, api.github.com — policy branch: confirmed-by-user (operator) for research-stage public primaries, within the cycle prompt's guardrails.

*Disposição provisória registrada; veredito é do `decision.md` (§5), aqui não se decide.*
