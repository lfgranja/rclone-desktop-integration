# Problem Definition: The README describes a product that no longer exists

- **Slug**: readme-rewrite
- **Created**: 2026-12-14
- **Inputs used**: intake.md, research.md (this assessment); user input (operator request S-2 in intake)

## Problem Statement

A first-time reader of this repository follows the `README.md` — the first thing GitHub shows `[EV]` — and is led to run a legacy Python/GTK GUI that is not the shipped product, to expect synchronization features the product does not have, and to set up rclone's RC interface in a way the shipped app cannot use, while the actual product (a Tauri desktop app with published `.deb`/`.rpm` installers) is never mentioned. The damage is observable from the files alone: the instructions, followed literally, do not produce the current product.

## Affected Users & Stakeholders

- **Users**: first-time visitors/readers of the GitHub repo landing on the README — they receive wrong install/run instructions (legacy GUI, `[WIP]` install, bare `--rc` mount) `[EV]` — research C1/C2.
- **Users**: contributors routed by the README to a misspelled `CONTRIBUTING` name and to legacy-tree development assumptions `[EV]` — research D9, fit-local #2/#24.
- **Stakeholders**: maintainers — support burden and wrong-tree issues from readers following legacy instructions `[INF]` (no observed support-load measurement; NC-2/`[NV]`); the operator who raised this assess (intake S-2, voice `operador`).
- Audience segmentation (end-user Linux reader vs contributor) is inseparable in `[NV]` evidence today — see Open Questions (NC-1 inherited).

## Goals

- A reader following only the README can identify what the shipped product is, where its installers are, and what mandatory environment/RC setup the app actually requires.
- No statement in the README asserts a capability, platform, or verification level that the repo's own evidence marks `[NV]` or that does not exist in the shipped product.
- The README stops teaching the legacy Python/GTK path and unsafe/insufficient RC setup as the way to run the product.

## Non-Goals

- Changing any product behavior, code, overlays, broker, or installer (documentation only).
- Creating a wiki, docs site, or documentation portal to replace the README.
- Claiming `[NV]` items as verified (Dolphin GUI load, cloud scenarios, Android SAF, fork-contract against a real daemon in the product app, real-window interaction).
- Judging success by superlatives ("best/perfect"); refuted as a criterion in research C6.
- Resolving the pre-existing dirty `AGENTS.md`/`OBJETIVO.md`/`ROADMAP.md` working-tree state (outside this assessment's write scope; wording uses the conservative union — research NC-3).

## Success Metrics

- **Install/run path completeness**: a fresh reader following the README reaches the documented preconditions (installers existed at `v0.0.9-alpha`: `.deb` amd64 + `.rpm` x86_64 `[EV]`; mandatory `RCLONE_CREDENTIAL_ROOT` `[EV]`) with zero missing mandatory steps — baseline today: install is `[WIP]`, mandatory env absent (research D6/D11).
- **Legacy-instruction absence**: zero occurrences of `python gui/main.py` as a run path, of selective-sync/offload-automatic claims, and of a bare `--rc` instruction without the authenticated-loopback requirement — baseline today: all three present (`README.md:11-12,24,27-31`).
- **`[NV]`-promotion absence**: zero statements presenting a union-`[NV]` item (research NC-3 list) as verified/supported — baseline today: Dolphin parity implied, cloud/Android intent presented as present product (`README.md:1,3`).
- **Link integrity**: every repo-relative link named in the README (e.g. `CONTRIBUTING.md`, `LICENSE`, releases) resolves — baseline today: contributing filename wrong (`README.md:35`).

## Cost of Inaction

The current instructions remain the first-read path. Readers who follow them run the wrong GUI or fail on an RC setup the app rejects, and may improvise around the failure by exposing the RC interface — which upstream documentation equates to shell access when reachable (`https://rclone.org/rc/`, research C2) `[EV]`. No gate catches this: no local check covers README content (research C4) `[EV]`. Do-nothing also leaves the shipped installers undiscoverable from the repo front door despite being published since `v0.0.4-alpha`/`v0.0.6-alpha` `[EV]`.

## Constraints

- Authority: README prose is subordinate to constitution, specs, ADRs, `AGENTS.md`, and executable config/code; it must not contradict them (fit-local #1).
- Evidence discipline: `[NV]` never becomes `[EV]` by inference; lab/CI-smoke/library-probe evidence must be described at exactly that level (fit-local #17, constitution `:76`).
- Secrets: examples may name env variables/flags only — never credential values, authenticated URLs, or daemon error text (fit-local #14).
- Shipped scope is Linux `.deb`/`.rpm`; macOS/Windows/Android appear, if at all, as spec intent, not shipped support (fit-local #8/#9).
- Any hardcoded version in the README will stale at the next bump (3 sync sites; fit-local #7) — wording must either avoid pinning or qualify "in this revision".

## Done Looks Like (observable behavior)

A reader who has never seen this repo can, from the README alone: (1) say in one sentence what the shipped app is and is not; (2) find the actual published installers for their Linux format; (3) name the mandatory environment variable and the authenticated-loopback RC requirement before launching; (4) find no instruction that runs the legacy GUI, no selective-sync/automatic-offload promise, and no `[NV]` capability presented as working. Each of these is checkable by reading the final README against research C1–C5.

## Open Questions

- NC-1 [NEEDS CLARIFICATION: language(s) and primary audience of the new README (EN-primary default is sourceable from repo precedent; PT-BR/bilingual convention remains `[NV]`)] — inherited from intake/research, no second destination here.
- NC-2 [NEEDS CLARIFICATION: observed reader-harm/demand signal beyond file inspection (issue #135 is internal tracking, not demand evidence)] — inherited `[NV]`; the problem statement above deliberately rests on falsity-by-inspection, which is `[EV]`, not on unmeasured harm.
