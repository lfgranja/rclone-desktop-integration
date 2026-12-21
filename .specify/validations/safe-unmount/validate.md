# Validate: 015 safe-unmount

**Data**: 2026-12-21 · **Branch**: `feature/015-safe-unmount` · **PR**: a abrir.

## Veredito

Aprovado para release, condicionado ao gate remoto do head final (CI do PR).

## O que foi validado

- Roteiro `.specify/validations/safe-unmount/test-roadmap.md` executado: `evidence.md` com a suíte Rust (348 passed, 8 skipped), a sonda ao vivo do fork, a ponte Tauri, o frontend (251 unit + e2e de remotes com o fluxo novo).
- Gate local `bash verify.sh` no head de código (log no PR) e gate remoto no CI.
- Requisitos: FR-001..FR-006 e FR-008..FR-010 cobertos por testes de domínio (decisão, dreno, timeout, renovação), de infra (contratos HTTP), de store (aviso, confirmar, drenar, timeout) e de componente (diálogo).
- FR-007 (gate na parada do daemon) adiado com gatilho nomeado no `converge.md` (a condição 4 do `decision.md` permite separação explícita).
- SC-001 (números iguais ao snapshot), SC-002 (timeout com relógio fake), SC-003 (dreno assíncrono e cancelável), SC-004 (fila indisponível: sem aviso no disconnect e espera até o timeout durante o dreno), SC-005 (escape usa o caminho RC atual) cobertos pelos testes citados.

## Riscos residuais

- A corrida final (arquivo fechado depois do último poll) é advisory por desenho; o escape nunca bloqueia.
- `fuse.conf` não participa desta feature.
- O polling usa o relógio do sistema; um relógio que salta não trava o dreno.
