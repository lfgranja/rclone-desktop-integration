# Implementation Plan: README verídico do produto shipped

**Feature**: `specs/008-readme-rewrite` · **Branch**: `feature/179-readme-rewrite` (base `origin/dev`)
**Input**: `spec.md` (FR-001…FR-010, SC-001…SC-005), `clarify.md` (Q1–Q3), assess `readme-rewrite` (`Verdict: go`, Option B)

## Summary

Substituir o `README.md` (40 linhas, descreve o legado Python/GTK) por um front door enxuto EN-primary do app Tauri shipped, delegando profundidade a primárias existentes (rclone.org, specs 005–007, releases, CONTRIBUTING). Mudança somente-documental: nenhum código, installer ou comportamento muda; nenhum bump de versão (assets inalterados).

## Technical Context

- **Superfície**: um único arquivo — `README.md` na raiz. Sem imagens novas (nenhum asset visual é `[EV]`; screenshots exigiriam captura real do app, fora do appetite, FR-008).
- **Restrições duras re-lidas no head da implementação** (não da memória do research):
  - Cadeia de subida: `apps/desktop/src-tauri/src/main.rs:33-56` — `RCLONE_RC_ENDPOINT` (default loopback `127.0.0.1:5572`), `RCLONE_CREDENTIAL_ROOT` **obrigatória** (diretório; arquivo da referência `rclone-rc` = `username:password` UTF-8, `libs/infra/src/rc/auth.rs:36-40`, `libs/domain/src/model.rs:789-800`), `RCLONE_DESKTOP_MOUNT_ROOT` (default `/mnt/rclone`), `XDG_RUNTIME_DIR` como gate de projeção/broker.
  - Formatos/versão: `apps/desktop/src-tauri/tauri.conf.json` (`targets: ["deb","rpm"]`) + assets da release vigente via `gh api …/releases` na data da escrita — o README linka a página de releases em vez de pinar versão (ou qualifica "nesta revisão").
  - Fronteira `[NV]`: lista do research (união WT∪HEAD), re-lida em `AGENTS.md` do head + `sources/` do assess.

## Structure (ordem das seções — núcleo GitHub Docs, sem template obrigatório)

1. Título + descrição de 1–2 linhas (o que é o app shipped).
2. O que ele faz — três painéis + overlays/broker, com capacidades gated nomeadas como gated (FR-001/FR-005).
3. O que ele não é — relação com o rclone upstream (CLI/motor; este app é a camada desktop sobre a RC API) (FR-001).
4. Instalar (Linux `.deb`/`.rpm` da página de releases; arquiteturas nomeadas; sem pin cru de versão) (FR-002).
5. Antes de lançar — setup obrigatório: credencial da RC (nome da variável, formato, zero valores) + RC autenticado em loopback; ponteiro para `https://rclone.org/rc/`; proibições explícitas (`--rc-no-auth`/bind não-loopback/`--rc` nu não são o caminho) (FR-003/FR-004).
6. Overlays de gerenciador — famílias suportadas, instalar/remover pelo app, comportamento efêmero (TTL de segundos; app precisa estar rodando), ações com destino escolhido no app (FR-001/FR-005).
7. Limitações — pré-release alpha; escopo Linux; itens `[NV]` em linguagem de usuário (FR-007).
8. Desenvolver — pré-requisitos (ponteiro Tauri docs), `npm ci`, comandos do crate Tauri, escopo real de `verify.sh` (não cobre o crate Tauri), mock `?mock=1` só-dev (FR-008).
9. Ajuda e contribuição — issues, `CONTRIBUTING.md`, árvore legada rotulada (FR-006).
10. Licença — AGPL-3.0 deste repo; upstream rclone MIT como fato separado (FR-010).

## Constitution Check

- `[NV]` nunca promovido (FR-005/FR-007) ✓ · segredos nunca em exemplo (FR-003/FR-004) ✓ · estado operacional continua no rclone (README não duplica config/cache) ✓ · prosa subordinada a spec/código (FR-008 delega em vez de reensinar) ✓ · nenhuma capacidade nova alegada ✓.

## Validation (roteiro antes do PR — Anexo B do ciclo 80/20)

Roteiro completo em `.specify/validations/readme-rewrite/test-roadmap.md`; aqui, os checks determinísticos que ele executa sobre o head exato:

1. Grep de padrões proibidos (SC-003) no `README.md` final — incl. `python gui/main.py`, `--rc-no-auth`, `WIP`, superlativos como claim.
2. Resolução de links relativos (SC-005, FR-010) — script curto listando alvos `](path)` e conferindo existência.
3. Checklist D1–D11 + cadeia de subida `main.rs:33-56` item a item (SC-001/SC-002) — leitura conferida, resultado no `evidence.md`.
4. `bash scripts/ci/docs_gates.sh` verde na worktree.
5. Scan anti-segredo do arquivo final (padrões `sk-`/`ghp_`/`token=`/`password=` com valor).

## Risks

- **Drift** (risco nomeado, research R9): README sem gate dedicado — mitiga-se com texto curto, delegação a primárias e nenhum pin de versão cru.
- **Escopo**: qualquer tentação de documentar wire format/contrato em profundidade viola FR-008 — specs 001/005/006 são a casa disso.
- **`[NV]` residual**: NC-2 (dano observado) segue `[NV]` e não-carregante; NC-1 resolvido por default registrado no clarify (EN-primary).
