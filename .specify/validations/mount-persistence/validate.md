# Validate: 017 mount-persistence

**Data**: 2026-12-21 · **Branch**: `feature/017-mount-persistence` · **PR**: a abrir.

## Veredito

Aprovado para release, condicionado ao gate remoto do head final (CI do PR).

## O que foi validado

- Roteiro `.specify/validations/mount-persistence/test-roadmap.md` executado: suíte Rust 366 passed/8 skipped (modelo, plano de reconciliação, store do perfil), frontend 270 unit e 17 e2e de remotes, captura real da seção de perfil.
- ADR 0009 aceita antes da primeira gravação (condição 1 do `decision.md`).
- Requisitos: FR-001 (intenção gravada, sem opções de mount), FR-002, FR-003/FR-004 (reconciliação uma vez por sessão; nunca desmonta por construção), FR-006 (órfãos exibidos e não montados; limpeza na UI pendente), FR-007, FR-008 (fora por decisão), FR-009/FR-010. FR-005 é parcial (intenção + desfechos, sem matriz por mount real) - registrado no converge.
- SC-001 coberto por testes de domínio do plano; SC-002 é estrutural (o plano não tem campo de unmount) sem teste de contagem na ponte; SC-003 por testes de store; SC-004 pelo store de arquivo; SC-005 pelo e2e do mock - teste de componente [NV].

## Riscos residuais

- Stale mount (`fusermount -uz`) fora da fatia (condição 3): a remoção de mount preso continua manual.
- O mount root pode não ser gravável em alguns ambientes: o erro é exibido honestamente e o app segue.
- Autostart no login é `defer` com gatilho (ADR + decisão de tray).
