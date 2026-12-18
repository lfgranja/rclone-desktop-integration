# Evidence — resolução C3 (ciclo 229)

| ID | Fonte | Saída | Resultado |
|---|---|---|---|
| S1 | PR #686, teste no device | `libgojni.so` carregou; `config/listremotes` status 200 | `[EV]` |
| S2 | `.specify/validations/real-fork-status-209/evidence.md` (2026-12-16) | stock: sem `vfs/file-status` (404); pin stub: `outside_any_mount` independente de mount (SUPERSEDED); pin correto com mount real: status real | `[EV]` |
| S3 | fonte do fork | `librclone.Initialize` não inicia RC/VFS | `[EV]` |

**Limites**: a decisão é do assess e cabe ao SWE ratificar; a UI de status Android fica `[NV]` até o gatilho. Nenhuma credencial lida.
