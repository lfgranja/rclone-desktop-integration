# Validate: 016 transfer-history

**Data**: 2026-12-21 · **Branch**: `feature/016-transfer-history` · **PR**: a abrir.

## Veredito

Aprovado para release, condicionado ao gate remoto do head final (CI do PR).

## O que foi validado

- Roteiro `.specify/validations/transfer-history/test-roadmap.md` executado: suíte Rust 355 passed/8 skipped (modelo, contagens e proptests; contratos HTTP com paths fixados), payload real do fork capturado, ponte Tauri ok, frontend com `check` limpo, testes do store e e2e do fluxo (histórico, reset confirmado, erro visível).
- Baseline do converge atualizado com entrada mínima (rito documentado do 013/014/015) e gate revalidado PASS.
- Requisitos: FR-001..FR-006 e FR-008..FR-009 cobertos por testes de domínio, infra, store e e2e; FR-007 (sem `/job/list`) garantido pela ausência de qualquer método de jobs.

## Riscos residuais

- `unmountall` afeta todos os mounts do daemon: confirmação em dois passos e o refresh existente refletem o resultado.
- O histórico acompanha o poll de 2 s; payload grande do daemon é exibido como veio, sem truncar números.
- Jobs ficam para uma fatia futura (invariante do `/job/list`).
