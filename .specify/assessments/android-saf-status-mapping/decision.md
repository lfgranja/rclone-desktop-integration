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
| `COLUMN_FLAGS` | bit `FLAG_PARTIAL` só para `Partial` (documento incompleto: o picker não o abre) |
| `mdmv_state` | chave exaustiva de `CanonicalState`, owned pela camada de domínio (consumida por T034 e pelo bridge): `local_available`, `remote_only`, `partial`, `pending_upload`, `uploading`, `error`, `unavailable`, `disconnected`, `cache_restarting`, `unmanaged` |
| `mdmv_percentage` | inteiro `0..=100` ou nulo (só `PendingUpload`/`Uploading`) |
| `mdmv_observed_at` | epoch ms de relógio de parede, convertido na fronteira do bridge (mesma convenção do `StatusDto`); `0` se o relógio faltar |
| `mdmv_stale` | `0`/`1`: `1` quando o adaptador marca stale ou a observação não é corrente para `now` |

O `proptest` de T034 opera sobre o conjunto de pares **válidos**:
`V = {(s, None) | s ∈ CanonicalState::ALL} ∪ {(s, Some(p)) | s ∈ {PendingUpload, Uploading}, 0 ≤ p ≤ 100}`
(212 pares). `encode` normaliza par inválido para `(s, None)` pela regra do domínio
(`with_observation` só retém percentual em estado de upload) e `decode` rejeita chave desconhecida.
A propriedade prova `decode(encode(v)) = v` para todo `v ∈ V`; para par inválido prova a
normalização declarada, não a identidade. `decode` de chave conhecida com percentual inválido
(fora de `0..=100` ou em estado não-upload) falha fechado para `(state, None)`; chave desconhecida
é erro.

## Regras

- O provider é read-only e exportado com `MANAGE_DOCUMENTS`; nenhum mount nativo, root ou escrita.
- O estado vem sempre da porta `StatusSource` via `StatusBridge`; o provider não consulta rclone
  nem guarda estado operacional (invariante 1–2).
- O bridge lê o estado atual a cada consulta; cache curto só para respeitar os 5 s.
- Sem provider/roots, `ProviderAvailability` avisa a indisponibilidade e a GUI segue com remotes.
- Percentual é descartado fora de `0..=100` e só existe para `PendingUpload|Uploading` (regra do domínio).
- `openDocument` abre `LocalAvailable`, `PendingUpload` e `Uploading` (todos com bytes locais);
  `Partial`, `RemoteOnly`, `Error`, `Unavailable`, `Disconnected`, `CacheRestarting` e `Unmanaged`
  falham com mensagem clara (o `FLAG_PARTIAL` marca o incompleto e o picker não o abre); nada de
  mount ou root.

## Condições e consequências

- T033/T034 podem ser escritos: o contrato de colunas é o fixture do teste.
- T035 implementa o provider e o bridge; T036 a disponibilidade/aviso.
- Precisa de toolchain Android (SDK/NDK/Gradle) e de emulação para o teste independente; ambos
  `[NV]` neste host. Nenhum device físico.
- Se colunas customizadas não sobreviverem ao picker real, o fallback é A1 (só SUMMARY), sem
  mudar o modelo.
- Ponte sob risco de ciclo de vida: o sistema pode iniciar o provider sem a activity do Tauri; o
  bridge precisa inicializar headless (ou como serviço) e a porta `StatusSource` é assíncrona sobre
  JNI síncrono. Se isso não fechar no emulador, B2 (socket) é o plano B declarado.
