# Test roadmap — docs-truth-20261215 (ciclo 187)

**Tipo:** GOVERNANÇA (falso-verde documental demonstrável). Sem FR/T novo e sem spec nova — fix direto (§4 do prompt 80/20): os três documentos afirmavam fatos que o código/config desmente.
**Base:** `origin/dev` @ `97f9889` (merge do PR #583). **Paths reivindicados:** `AGENTS.md`, `OBJETIVO.md`, `ROADMAP.md`, esta pasta. Ciclo 186 (`OverlayHosts.svelte`) é posse alheia ativa — disjunto, intocável.
**Consumidor:** sessões futuras do ALVO e o operador lendo `ROADMAP.md`/`OBJETIVO.md` como estado corrente.

## Pré-condições

- [ ] `git fetch origin dev main` executado; `origin/main` ancestral de `origin/dev`.
- [ ] Nenhum PR aberto para `dev`/`main` no instante da abertura (`gh pr list --state open`).

## Passos (ação → resultado esperado | automatizável?)

1. `sh scripts/ci/docs_gates.sh` → 4× PASS (sdd-completeness, work-order-dag, task-id-uniqueness, converge-append-only). | sim
2. `bash scripts/ci/check_secrets.sh` → 0 findings. | sim
3. Auditoria claim-a-claim (cada afirmação nova dos docs ↔ fonte executável):
   - painéis com utilities Tailwind ↔ presença/ausência de `<style>` nos componentes;
   - `lucide-svelte` ligado, `shadcn-svelte`/`cn()` ausentes ↔ `apps/desktop/package.json`;
   - auto-refresh status+remotes+transfers 2s ↔ `startAutoRefresh(2000)` em `App.svelte`;
   - contagem de tasks por spec ↔ `- [x]`/`- [ ]` em `specs/*/tasks.md`;
   - fallback `index.html` ↔ `svelte.config.js`;
   - estado git/CI/release ↔ `fetch` + `gh pr list` + `gh run list` + `gh release view` ao vivo.
   → toda afirmação nova confirma ou o diff é corrigido antes do commit. | sim
4. `git diff --stat origin/dev` → somente os 3 documentos + esta pasta; zero código/config. | sim
5. CI do PR (path docs-only do `ci.yml`: classifier → docs checks + secrets) → GREEN no head exato, com recheck imediato pré-merge. | sim (remoto)
6. ACR independente (revisor sem a autoavaliação do autor, ≤2 rounds) → sem blocker determinístico. | não (humano/agente)

## Capturas

N/A — sem superfície de usuário (documentação apenas). Nenhuma imagem de evidência.

## Rollback

Pré-merge: fechar o PR sem merge. Pós-merge: `git revert` do merge commit em `dev` (docs-only, sem consumidor de runtime).
