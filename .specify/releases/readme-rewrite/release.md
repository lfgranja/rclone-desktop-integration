# Release: readme-rewrite (008) — docs-only

**Data**: 2026-12-14 · **Pré-requisito R4**: `.specify/validations/readme-rewrite/validate.md` aprovado (2026-12-14)

## Versão

**Sem bump.** Mudança somente de documentação (`README.md` + artefatos SDD): nenhum comportamento do produto, asset de release ou versão muda; os instaladores publicados (`v0.0.9-alpha` e anteriores) permanecem intactos. Sem `CHANGELOG.md` de produto — o registro da mudança é este artefato + o PR.

## O que muda para o usuário

- A página inicial do repositório passa a descrever o app Tauri shipped, seus instaladores Linux reais e o setup obrigatório (credencial + RC autenticado em loopback), em vez do GUI legado Python/GTK.
- Nenhuma funcionalidade nova ou removida no produto.

## Ligação FR/T/bug

- FR-001…FR-010 de `specs/008-readme-rewrite/spec.md`, tasks T001–T005 → issues R6 #564, #565, #566, #567, #568.
- Referencia (sem fechar) a issue pré-existente #135/T039: a parte "completar o README" é atendida; a parte do `verify.sh` não fazia parte deste escopo.

## Rollback

Reverter o commit do PR (ou restaurar o `README.md` anterior via `git checkout <base> -- README.md` em commit novo). Nenhum dado, release ou tag é afetado; não há migração nem comunicação corretiva necessária além de uma nota no PR.

## Comunicação

Descrição do PR (template Anexo D) com contexto, mudanças, testes (roteiro + evidence), riscos/rollback e a seção `## Issues addressed by this PR` com a chave R6 completa.

- **Status (2026-12-19, SWE)**: superseded pelo release train do produto (`v0.0.x-alpha`, R7 único). Documento preservado como registro histórico; a spec 003 mantém o único R7 por spec.
