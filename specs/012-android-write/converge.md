# Converge: 012-android-write

Append-only. Resolve o que a implementação e a ACR do #707 fixaram; nunca renumera nem reescreve a spec.

## 2026-12-19 — resoluções da implementação (PR #707)

- **FR-006 (overwrite/conflict)**: política explícita = last-write-wins por documento, serializada (uma escrita por documento por vez, `StagedWrite.begin` recusa a segunda). Não há merge de conteúdo nem versionamento. `copyfile`/`movefile` sobrescrevem o destino; a escrita de conteúdo só ocorre no commit.
- **FR-002 (delete de diretório)**: `operations/rmdir` apenas; diretório não vazio é recusado pelo engine e o provider reporta erro. Nunca apaga em cascata.
- **FR-003 (rename de diretório)**: não suportado na v1 — `operations/movefile` é file-only. `FLAG_SUPPORTS_RENAME` não é mais anunciada para diretórios e `renameDocument` de diretório falha fechado.
- **FR-007 (erro após fechar o FD)**: limitação registrada — a falha de upload após o fechamento do FD não é reportável ao cliente SAF (o contrato de `openDocument` não devolve erro no close). O provider descarta o staging e mantém o destino intacto; nenhum estado falso é publicado.
- **FR-008 / US3 cenário 1**: durante a escrita o documento reporta `pending_upload` sem percentual (total desconhecido até o upload concluir); percentual só quando o engine informa um total real. Não se inventa número.
- **Edge case "FD fechado sem bytes"**: implementado por contagem de bytes copiados; zero bytes ⇒ `cancel()` (nunca trunca o destino). `createDocument` de arquivo vazio continua sendo um upload intencional de 0 bytes.
- **Cancelamento**: `CancellationSignal` de `openDocument` agora cancela a sessão e fecha o lado de leitura; conteúdo parcial nunca é commitado.
- **Limitação de arquitetura**: o FD de escrita é um pipe não-seekable; clientes SAF que exigem seek/ftruncate não são suportados na v1. `createDocument` bloqueia a thread do binder durante o upload.
- **Flags por remote**: `canWrite()` é do provider inteiro; um remote somente-leitura anuncia escrita e falha honestamente na operação.
