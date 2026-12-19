# Release: first-run-setup-ui (009) — sem bump nesta leva

**Data**: 2026-12-15 · **Pré-requisito R4**: `.specify/validations/first-run-setup-ui/validate.md` aprovado (2026-12-15)

## Versão

**Sem bump.** A mudança entra em `dev` e é publicada na próxima promoção/release (bump sincronizado nos três sítios + entrada de `CHANGELOG.md` são da leva de release, política do repo desde o assess `auto-release-main`). Nenhum asset publicado (`v0.0.9-alpha` e anteriores) é alterado por este PR.

## O que muda para o usuário

- Sem credencial/endpoint válidos, o app não morre mais antes da janela: abre um painel de diagnóstico de primeira execução que lista o que falta (rclone, env/arquivo de credencial, endpoint, daemon na porta) com o comando externo exato de conserto por item e família (`.dnf`/`.apt`), e reverifica ao vivo.
- O painel não instala nada, não sobe o daemon, não escreve credencial e não lê `rclone.conf`; com tudo pronto, o app abre exatamente como antes.
- Nenhum comando mutante é alcançável no modo pré-flight (handler com um único comando read-only).

## Ligação FR/T/bug

- FR-001…FR-010 de `specs/009-first-run-setup-ui/spec.md`, tasks T001–T008 → issues R6 #588 (T001), #589 (T002), #590 (T003), #591 (T004), #592 (T005), #593 (T006), #594 (T007), #595 (T008).

## Rollback

Reverter o merge do PR em `dev` (commit de revert) restaura o exit-sem-janela anterior. Não há migração de dados nem estado persistido novo (diagnóstico é stateless); nenhum tag/release é afetado.

## Comunicação

Descrição do PR (template Anexo D) com contexto, mudanças, testes (roteiro + evidence), riscos/rollback e a seção `## Issues addressed by this PR` com as chaves R6 completas.

- **Status (2026-12-19, SWE)**: superseded pelo release train do produto (`v0.0.x-alpha`, R7 único). Documento preservado como registro histórico; a spec 003 mantém o único R7 por spec.
