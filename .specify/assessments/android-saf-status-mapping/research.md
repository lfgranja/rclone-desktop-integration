# Research — SAF, colunas e ponte de estado

Rótulos: `[NV · doc]` = lido na documentação oficial, não exercitado ao vivo neste host;
`[EV]` = verificado no repositório; `[INF]` = inferência declarada.

## 1. O contrato do `DocumentsProvider`

O provider implementa `queryRoots`, `queryDocument`, `queryChildDocuments`, `queryRecentDocuments`,
`querySearchDocuments` e `openDocument`; é declarado no manifesto com a permissão
`android.permission.MANAGE_DOCUMENTS` e o intent `android.content.action.DOCUMENTS_PROVIDER`
`[NV · doc]` — https://developer.android.com/guide/topics/providers/create-document-provider

Os roots devolvem `COLUMN_ROOT_ID`, `COLUMN_TITLE`, `COLUMN_FLAGS`, `COLUMN_MIME_TYPES` e afins;
os documentos devolvem `COLUMN_DOCUMENT_ID`, `COLUMN_DISPLAY_NAME`, `COLUMN_SUMMARY`, `COLUMN_SIZE`,
`COLUMN_MIME_TYPE`, `COLUMN_FLAGS`, `COLUMN_LAST_MODIFIED` `[NV · doc]` —
https://developer.android.com/reference/android/provider/DocumentsContract.Document

**Fato de desenho**: não existe coluna padrão de “estado do rclone”. `COLUMN_SUMMARY` é texto
livre exibido por alguns clientes; `COLUMN_FLAGS` tem bits padrão (ex.: `FLAG_PARTIAL`). Um
provider pode incluir colunas extras no seu `Cursor`, mas clientes genéricos as ignoram
`[INF]` (o picker do sistema usa as colunas padrão; comportamento de cada cliente não é garantido).

## 2. Tauri 2 em Android

O Tauri 2 tem suporte mobile (Android/iOS), com projeto Android gerado no build e pré-requisitos
de SDK/NDK `[NV · doc]` — https://v2.tauri.app/develop/ (pré-requisitos: https://v2.tauri.app/start/prerequisites/). Neste host não há SDK/NDK `[EV:
`command -v sdkmanager` vazio]`; a venue de emulador foi provada em runner gratuito (ciclo 151,
`.specify/validations/android-emulator-lab/`).

## 3. Pontes possíveis entre Kotlin e o núcleo Rust

| Opção | Como funciona | Latência | Complexidade | Testável sem device |
|---|---|---|---|---|
| **JNI** | Kotlin chama símbolos `extern "system"` exportados pela `cdylib` Rust no mesmo processo | baixa (in-process) | média (marshalling, segurança de ponteiros) | parcial (JVM com lib carregada) |
| **Socket Unix local** | Provider conecta ao broker do app (padrão já usado no desktop) | baixa-média | baixa (protocolo simples) | sim (Rust + JVM fake) |
| **`ContentProvider.call`** | Rust chama o provider por `ContentResolver.call` | média | média | sim |

`[EV]` O desktop já usa broker Unix para ações de overlay; reutilizar o padrão reduziria superfície nova.

## 4. Restrições do repositório

- Sem mount nativo/root no Android (CL003, FR-020) `[EV]`.
- Sem duplicar estado operacional; só `Preference` no store local `[EV]`.
- Portas no domínio; adaptadores na infra; superfícies finas `[EV]`.
- `proptest` é o padrão para invariantes (`constitution.md` princípio II) `[EV]`.

## 5. O que a pesquisa não resolve

Se um cliente de seletor mostra `COLUMN_SUMMARY`; se colunas customizadas sobrevivem ao
picker do sistema; se `openDocument` de arquivo não-cacheado consegue acionar o download do
rclone. Essas três ficam `[NV]` até o emulador/dispositivo.
