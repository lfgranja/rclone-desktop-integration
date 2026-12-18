# Problem — o estado canônico não cabe no SAF como está

## O que o usuário precisa

No seletor de documentos do Android, ele navega nos remotes, abre arquivos já em cache e
consulta o estado de cache/upload de um arquivo (US4, FR-020). O estado mostrado precisa
coincidir com o do painel em até 5 s (US4 cenário 2). Sem provider compatível, o app avisa e
mantém remotes/preferências funcionando (FR-021), sem tentar mount nativo.

## Fatos do domínio `[EV]`

- O estado canônico tem **dez** variantes (`CanonicalState::ALL`) e o percentual só existe
  para `PendingUpload|Uploading`, preso a `0..=100` (`AGENTS.md`, `libs/domain/src/model.rs`).
- O produto nunca duplica estado operacional: a apresentação consome a porta `StatusSource`
  (`OBJETIVO.md` invariante 1–2).
- O contrato do rclone é trocável (fork/upstream) e não congelado.

## Lacunas

1. **SAF não tem coluna de estado.** O contrato de documento do Android expõe nome, resumo,
   tamanho, MIME, flags e datas — não “estado do rclone”. É preciso decidir o que usar e o que
   um cliente genérico verá.
2. **Fonte de estado.** O `DocumentsProvider` roda no processo Android; o núcleo Rust do app
   também. Falta definir o canal (JNI, socket, `call`) e como o provider lê o estado atual.
3. **Sem perda observável.** T034 exige um `proptest` sobre os dez estados e `percentage`,
   provando ida-e-volta estado→coluna→estado.
4. **Estrutura de roots.** Um root por remote, um root único, ou roots sintéticos por estado?
   Isso muda a navegação do usuário.
5. **Semântica de abertura.** “Arquivos em cache podem ser abertos” (US4). O que fazer com
   arquivo só-remoto: recusar com erro claro, ou acionar download pelo rclone?
6. **Fallback.** Detectar provider ausente/incompatível e avisar sem derrubar remotes.

## `[NV]` honestos

- Como clientes de picker reais renderizam `COLUMN_SUMMARY` e colunas customizadas.
- Suporte/comportamento do Tauri 2 em Android no detalhe (runtime real, não só build).
- Comportamento de `openDocument` para arquivos não-cacheados via VFS do rclone.
- Teste em emulador/dispositivo real (venue de emulador provada em CI, ciclo 151).
