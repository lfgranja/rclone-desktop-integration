# Validate: 020 remote-browser

**Data**: 2026-12-21 · **Branch**: `feature/020-remote-browser` · **PR**: a abrir.

## Veredito

Aprovado para release, condicionado ao gate remoto do head final (CI do PR).

## O que foi validado

- Roteiro `.specify/validations/remote-browser/test-roadmap.md` executado: domínio 156, contratos 6, store 48, e2e 19.
- Requisitos: FR-001 (listar), FR-002 parcial (stat existe na porta/adapter com contrato, sem comando/UI - corte no converge), FR-003/FR-004/FR-005 (mkdir, mover e apagar; dois passos só nas destrutivas), FR-006 (cópia async), FR-007 parcial (ações gateadas por fsinfo no painel; a fonte única do domínio ainda não é a UI), FR-008, FR-009, FR-010.
- SC-001 (contrato da listagem), SC-002 (zero chamadas sem confirmação; uma com), SC-005 (guard de caminho) cobertos por testes; SC-003/SC-004 parcialmente (habilitação testada no domínio; job no painel é o fluxo existente de transferências).

## Riscos residuais

- A captura real do navegador depende do app sob Xvfb (registrada quando obtida).
- O painel de transferências acompanha o job via `core/stats`; sem teste de integração dedicado da cópia.
- Backends sem suporte: desabilitado pelo fsinfo; sem fsinfo, o daemon decide com erro fixo.
