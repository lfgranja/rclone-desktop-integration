# Evidence — docs-truth-20261215 (ciclo 187)

**Base:** `origin/dev` @ `97f9889` (merge do PR #583). **Head do PR:** ver corpo do PR (CI ao vivo).
**Data/hora:** 1ª execução 2026-12-15T14:01–14:02Z (pré-commit); reexecução pós-ACR rodada 1 às 2026-12-15T14:06:35Z; reexecução pós-ACR rodada 2 às 2026-12-15T14:08:55Z, todas nesta worktree.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `sh scripts/ci/docs_gates.sh` | `sdd-completeness: PASS (spec_dirs=8 gaps=0)`; `work-order-dag: PASS (tasks=40 edges=62)`; `task-id-uniqueness: PASS (tasks_files=8 duplicates=0)`; `converge-append-only: PASS (files=8 baselined=8)` | PASS |
| 2 | `bash scripts/ci/check_secrets.sh` | `secrets-hygiene: PASS (scanned 932, 0 findings)` na 1ª execução; reexecução pós-ACR `scanned 933, 0 findings` (contagens diferem porque os arquivos desta pasta entraram no escopo) | PASS |
| 3a | `<style>` por componente (`apps/desktop/src/lib/components/*.svelte`) | Sem `<style>`: `OverlaySetup`, `PathManager`, `StateSpectrum`, `StatusTile`, `TransfersPanel`. Com `<style>`: `OverlayHosts`, `OverlayNotice`, `RemoteManager`, `StatusBar` — bate exatamente com a lista “adotados × restantes” escrita nos docs | PASS |
| 3b | `lucide-svelte`/`shadcn` em `apps/desktop/package.json` | `lucide-svelte: ^1.0.1`; shadcn **ausente**; `@tailwindcss/vite: ^4.3.5` | PASS |
| 3c | `startAutoRefresh(2000)` em `apps/desktop/src/App.svelte` | 3 ocorrências (status, remotes, transfers) | PASS |
| 3d | Contagem `- [x]`/`- [ ]` em `specs/*/tasks.md` | 001: 0/40 · 002: 0/20 · 003: 7/0 · 004: 8/0 · 005: 12/0 · 006: 12/0 · 007: 6/0 · 008: 5/0 | PASS |
| 3e | `fallback: 'index.html'` em `svelte.config.js` | presente | PASS |
| 3f | Estado git/CI/release ao vivo | `fetch` rc=0; `gh pr list --state open` = `[]`; últimos 15 runs CI `success` (head `97f9889`, run 49553467437, heavy 13:40:30Z→13:54:18Z); `gh release view v0.0.9-alpha` com `.deb`+`.rpm` | PASS |
| 4 | `git diff --stat origin/dev` (pré-commit) | Só `AGENTS.md`, `OBJETIVO.md`, `ROADMAP.md` (+ esta pasta); zero código/config | PASS |
| 5 | CI remota do PR (path docs-only) | a colar no corpo do PR com o head SHA exato | pendente no commit |
| 6 | ACR independente | Rodada 1: **correct-with-findings** (1 medium + 3 low, sem blocker) — achados conferidos contra as fontes e corrigidos no commit pós-ACR; rodada 2: **correct-with-findings** (achados 1/2/4 resolvidos; resíduo low do achado 3 — cláusula “nenhum PR aberto” em presente + cláusulas sem data — corrigido no commit seguinte com reexecução local dos gates às 14:08:55Z, sem rodada 3 por teto de 2 rounds; par: autor=sessão principal `opencode-go/muse-ember-1.1-free` → revisor=subagente `general` de contexto limpo, sem a autoavaliação do autor; veredito completo no comentário do PR) | PASS rodadas 1–2 (resíduo low corrigido e reexecutado localmente) |

## `[NV]` explícito

- Janela Tauri real, carga do Dolphin em GUI real, daemon fork/upstream real em produção, remote de nuvem real, Android/SAF: **nada disso é afirmado como verificado** — os docs corrigidos mantêm esses itens como `[NV]`/0%.
- Percentuais de progresso (~97–98% Linux, ~60% multiplataforma) são estimativas de leitura do `ROADMAP.md` §3, não gates.
