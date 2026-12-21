# Validate: 018 remote-form

**Data**: 2026-12-21 · **Branch**: `feature/018-remote-form` · **PR**: a abrir.

## Veredito

Aprovado para release, condicionado ao gate remoto do head final (CI do PR).

## O que foi validado

- Roteiro `.specify/validations/remote-form/test-roadmap.md` executado: Rust 373 passed/8 skipped, ponte Tauri 13 suítes + clippy, frontend 272 unit e 17 e2e de remotes (formulário tipado envia os parâmetros), sonda ao vivo do fork.
- Requisitos: FR-001/FR-002 (campos anunciados e tipados), FR-004 (payload mapa com trim), FR-005 (desconhecido → texto avisado), FR-006 (schema indisponível → livre), FR-007 (segredo mascarado, DTO sem segredo), FR-008 (troca de provedor reinicia), FR-009 (nenhuma escrita nova); FR-003 (avançadas + busca) implementado no painel com avançadas recolhidas (busca textual fica como melhoria - registrada no converge).
- SC-001..SC-005 cobertos por testes de componente/store/contrato, exceto o item de busca citado.

## Riscos residuais

- Provedores com muitas opções dependem de "avançadas"; a busca por nome fica para a próxima fatia.
- O schema é estático (sem condicionais): valores condicionais são validados só pelo daemon no create.
- O e2e agregado local depende do servidor aquecido (flake de cold start documentado); o CI remoto é autoritativo.
