# Validate: 019 capability-discovery

**Data**: 2026-12-21 · **Branch**: `feature/019-capability-discovery` · **PR**: a abrir.

## Veredito

Aprovado para release, condicionado ao gate remoto do head final (CI do PR).

## O que foi validado

- Roteiro `.specify/validations/capability-discovery/test-roadmap.md` executado: Rust 382 passed/8 skipped (mapa fail-open, features por fs, contratos HTTP), ponte Tauri com fmt/clippy/test verdes, frontend com a suíte unitária verde.
- Gate completo `bash verify.sh` PASS no head de código + gates do crate Tauri; o CI remoto do PR é o gate autoritativo do head final.
- Requisitos: FR-001..FR-005 (mapa, fsinfo, fail-open, sem erro novo, sem afirmação sem anúncio), FR-006 (consumidores: transferências - seção e ações - e perfil de mounts; o formulário do provedor consulta `config/providers`), FR-007 (sem persistência), FR-008 (sem segredo, erros fixos). FR-002 tem o comando e o contrato do adapter; sem teste dedicado do comando e sem consumidor de UI (entra com o #7) - registrado no converge.

## Riscos residuais

- Esconder ação por engano: mitigado pelo fail-open e pelo proptest (mapa vazio nunca esconde).
- O mapa vale a sessão: um daemon trocado a quente só é refletido ao reabrir.
- E2E do gate não adicionado (registrado no converge).
