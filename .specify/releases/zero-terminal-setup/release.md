# Release: zero-terminal-setup (010, tranches 1+2) — sem bump nesta leva

**Data**: 2026-12-15 (tranche 1) · 2026-12-16 (tranche 2) · **Pré-requisito R4**: `.specify/validations/zero-terminal-setup/validate.md` aprovado para as duas tranches

## Versão

**Sem bump.** O núcleo zero-terminal entra em `dev` e é publicado na próxima promoção/release (bump sincronizado nos três sítios + entrada de `CHANGELOG.md` são da leva de release). Nenhum asset publicado é alterado por este PR.

## O que muda para o usuário

- O painel de primeiro uso deixa de ser só leitura: quando falta o binário rclone, a credencial RC ou o daemon, a própria janela resolve — baixa a versão pinada verificada por usuário, gera a credencial em arquivo `0600` sem sobrescrever existente (a senha nunca aparece na tela) e sobe o daemon autenticado por um serviço de usuário gerado pelo app.
- A raiz da credencial passa a ser resolvida pelo app (env `RCLONE_CREDENTIAL_ROOT` quando presente; senão o padrão por usuário) — export manual deixa de ser pré-condição.
- Com tudo pronto, fechar e reabrir o app entra no painel principal como antes; daemon manual já rodando é adotado, nunca morto nem disputado.
- Falhas ganham nome na tela (`checksum_mismatch`, rede indisponível, `systemd --user` indisponível etc.) e os comandos de terminal seguem como saída manual equivalente.

## Ligação FR/T/bug

- FR-001…FR-006 + FR-008 (tranche 1) de `specs/010-zero-terminal-setup/spec.md`, tasks T001–T008 → issues R6 #610 (T001), #611 (T002), #612 (T003), #613 (T004), #614 (T005), #615 (T006), #616 (T007), #617 (T008).
- FR-007 (tranche 2, wizard OAuth): tasks T009–T011 → issues R6 #618 (T009), #619 (T010), #620 (T011). O que muda para o usuário na tranche 2: criar remote OAuth (Drive, OneDrive, Dropbox, pCloud, Box) pelo assistente guiado — o browser abre na autorização do provedor e o remote aparece criado, sem terminal e sem colar token; provedores de credencial seguem o formulário de parâmetros já existente.

## Rollback

Reverter o merge do PR em `dev` (commit de revert) restaura o painel somente-leitura da spec 009. Em máquina de usuário, os artefatos criados pela GUI são removíveis manualmente (`systemctl --user disable --now rclone-desktop-integration-rcd`; apagar `~/.local/bin/rclone` e o arquivo de credencial gerado). Nenhum tag/release é afetado.

## Comunicação

Descrição do PR (template Anexo D) com contexto, mudanças, testes (roteiro + evidence), capturas antes/depois, riscos/rollback e a seção `## Issues addressed by this PR` com as chaves R6 completas.

- **Status (2026-12-19, SWE)**: superseded pelo release train do produto (`v0.0.x-alpha`, R7 único). Documento preservado como registro histórico; a spec 003 mantém o único R7 por spec.
