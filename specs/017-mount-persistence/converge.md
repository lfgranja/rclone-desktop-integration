# Converge: 017 mount-persistence

Append-only. Cada item registra o que mudou em relação ao plano original e por quê.

## 2026-12-21

- O perfil é um arquivo próprio `mounts.json` (ADR 0009), não o store `Preference` (que segue não fiado - ADR 0008).
- Stale mount (`fusermount -uz`) fica fora da fatia: exige revisão de segurança de novo spawn (condição 3 do `decision.md`). Gatilho: a próxima mudança que precisar remover mount preso.
- Reconciliação roda uma vez por sessão, reivindicada no backend (`claim_reconciliation`), para nunca remontar o que o usuário desmontou (FR-004).
- A intenção é atualizada em `mountWith`/`performDisconnect` do store (montar/desmontar pelo app); falha do perfil é reportada sem fingir que a intenção foi salva.
