# Validate: 017 mount-persistence

**Data**: 2026-12-21 · **Branch**: `feature/017-mount-persistence` · **PR**: a abrir.

## Veredito

Aprovado para release, condicionado ao gate remoto do head final (CI do PR).

## O que foi validado

- Roteiro `.specify/validations/mount-persistence/test-roadmap.md` executado: suíte Rust 366 passed/8 skipped (modelo, plano de reconciliação, store do perfil), frontend 270 unit e 17 e2e de remotes, captura real da seção de perfil.
- ADR 0009 aceita antes da primeira gravação (condição 1 do `decision.md`).
- Requisitos: FR-001/FR-002 (intenção gravada ao montar/desmontar), FR-003/FR-004 (reconciliação uma vez por sessão, nunca desmonta nem remonta na sessão), FR-005 (intenção × realidade no painel), FR-006 (órfãos exibidos e não montados), FR-007 (falha por remote não derruba), FR-008 (sem autostart/enable), FR-009/FR-010 (sem segredo; verdade no rclone).
- SC-001..SC-005 cobertos por testes de domínio, store de arquivo, store de UI e e2e.

## Riscos residuais

- Stale mount (`fusermount -uz`) fora da fatia (condição 3): a remoção de mount preso continua manual.
- O mount root pode não ser gravável em alguns ambientes: o erro é exibido honestamente e o app segue.
- Autostart no login é `defer` com gatilho (ADR + decisão de tray).
