# Converge: 017 mount-persistence

Append-only. Cada item registra o que mudou em relação ao plano original e por quê.

## 2026-12-21

- O perfil é um arquivo próprio `mounts.json` (ADR 0009), não o store `Preference` (que segue não fiado - ADR 0008).
- Stale mount (`fusermount -uz`) fica fora da fatia: exige revisão de segurança de novo spawn (condição 3 do `decision.md`). Gatilho: a próxima mudança que precisar remover mount preso.
- Reconciliação roda uma vez por sessão, reivindicada no backend (`claim_reconciliation`), para nunca remontar o que o usuário desmontou (FR-004).
- A intenção é atualizada em `mountWith`/`performDisconnect` do store (montar/desmontar pelo app); falha do perfil é reportada sem fingir que a intenção foi salva.

## 2026-12-21 - ACR

- Opções de mount não são persistidas nesta fatia: o perfil guarda remote/desejado/atualizado e a reconciliação remonta com defaults. Gatilho: a próxima mudança no diálogo de mount (levar o draft do 014 para o perfil).
- FR-005 parcial: o painel mostra a intenção salva e os desfechos da reconciliação; a matriz completa com mounts não gerenciados fica para a próxima fatia. Gatilho: a próxima mudança no painel de perfil.
- FR-006: o órfão é exibido e nunca montado, mas a limpeza pelo usuário ainda não tem ação na UI. Gatilho: a próxima mudança no painel de perfil.
- Reconciliação usa `validate_remote_name` do caminho IPC antes de derivar o mount point (o perfil é entrada persistida).
- Fumaça de concorrência do arquivo de perfil (dois apps) e symlink no temporário: o store usa nome fixo de temporário; gatilho: a próxima mudança no store ou adoção do `SecureFileCreator`.
