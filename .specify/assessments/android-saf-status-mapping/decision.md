# Decision — contrato SAF para o estado canônico

## Veredito: go

Escopo estreito: **apresentação A2** (SUMMARY + colunas customizadas), **ponte B1** (JNI) com
plano B B2 (socket), **roots C1** (um por remote) e **abertura D1** (só cache). Refina a US4 da
spec 001; não cria spec nova nem altera FR-020/FR-021.

## Contrato proposto

`queryDocument`/`queryChildDocuments` devolvem, por documento:

| Coluna | Valor |
|---|---|
| `COLUMN_DISPLAY_NAME` | nome real do arquivo (inalterado) |
| `COLUMN_SUMMARY` | texto humano localizado: `Em cache`, `Remoto`, `Parcial`, `Enviando 75%`, `Erro`, … |
| `COLUMN_FLAGS` | bit `FLAG_PARTIAL` só para `Partial` |
| `mdmv_state` | chave estável do estado canônico (`local_available`, `remote_only`, …) |
| `mdmv_percentage` | inteiro `0..=100` ou nulo (só `PendingUpload`/`Uploading`) |
| `mdmv_observed_at` | epoch ms da observação |
| `mdmv_stale` | `0`/`1` |

O `proptest` de T034 prova: para todo estado em `CanonicalState::ALL` e percentual válido,
`encode(state, percentage)` → colunas → `decode` devolve o mesmo par, com percentual só nos
dois estados que o admitem.

## Regras

- O provider é read-only e exportado com `MANAGE_DOCUMENTS`; nenhum mount nativo, root ou escrita.
- O estado vem sempre da porta `StatusSource` via `StatusBridge`; o provider não consulta rclone
  nem guarda estado operacional (invariante 1–2).
- O bridge lê o estado atual a cada consulta; cache curto só para respeitar os 5 s.
- Sem provider/roots, `ProviderAvailability` avisa a indisponibilidade e a GUI segue com remotes.
- Percentual é clampado e só existe para `PendingUpload|Uploading` (regra do domínio).
- `openDocument` de arquivo só-remoto falha com mensagem clara; nada de mount ou root.

## Condições e consequências

- T033/T034 podem ser escritos: o contrato de colunas é o fixture do teste.
- T035 implementa o provider e o bridge; T036 a disponibilidade/aviso.
- Precisa de toolchain Android (SDK/NDK/Gradle) e de emulação para o teste independente; ambos
  `[NV]` neste host. Nenhum device físico.
- Se colunas customizadas não sobreviverem ao picker real, o fallback é A1 (só SUMMARY), sem
  mudar o modelo.
