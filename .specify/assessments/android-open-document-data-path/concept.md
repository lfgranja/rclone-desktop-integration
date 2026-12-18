# Concept — opções para bytes e para a ponte

## A. Como o `openDocument` entrega bytes

| Opção | O que é | Arquivos em cache | Só-remotos | App fechado | Custo/risco | Derruba se |
|---|---|---|---|---|---|---|
| **A1. librclone in-process + `openProxyFileDescriptor`** (recomendada) | Go compilado no app via gomobile; callback lê `operations/getfile` (ou export novo `Open/ReadAt/Close`) | via VFS só se houver instância VFS; `getfile` lê o objeto | sim, em chunks | sim (biblioteca no processo) | AAR/APK e RAM `[NV]`; sem listener | AAR inviável no emulador ou `getfile` não servir mídia |
| **A2. RC local/externo + endpoint de leitura** | Provider chama um daemon rclone (app ou externo) | sim (VFS do daemon) | sim | não (precisa do daemon) | zero APK se externo, mas exige daemon + porta | daemon não estiver rodando |
| **A3. `serve http` em loopback** | Provider proxia HTTP do rclone | sim com cache full | sim | não (servidor precisa viver) | mais um listener e auth | `librclone` não inicia servidor |
| **A4. Ler o cache do VFS direto** | Provider abre caminhos do cache | só ranges baixados | não | não | layout interno, locks | nada popula o cache sem VFS |
| **A5. Não fazer** | `openDocument` segue fail-closed | não | não | — | zero | FR-020 fica incompleta |

`Recommended option: A1` (menor superfície: sem listener, sem mount, sandbox do app), com A2 como
plano B declarado se o AAR não fechar.

## B. Como a ponte de estado inicializa sem Activity

| Opção | Ciclo de vida | Async sobre sync | Testável em emulador | Disposição |
|---|---|---|---|---|
| **B1. JNI in-process, init lazy no 1º uso** (recomendada) | provider é componente do sistema; `onCreate` é main thread, `query` vem de Binder | `block_on_poll` já existe no crate | sim, com `.so` empacotado | ADAPT |
| **B2. Serviço vinculado/foreground** | bind assíncrono; FGS tem restrição de start, type e teto de 6 h | mensageria | sim | AVOID nesta fatia |
| **B3. Socket Unix** | só enquanto o app vive; sem `XDG_RUNTIME_DIR` no Android | servidor pequeno | sim | DEFER (plano B) |
| **B4. Go/librclone direto para status** | se o engine for Go, o status pode nascer lá | nativo | sim | DEFER (decisão de engine) |

`Recommended option: B1`, condicionada a empacotar o `.so` e inicializar o core fora de
`onCreate`; B3 só se o JNI não fechar.

## Fora do shape

Mount nativo, root, escrita, sincronização entre dispositivos, servidor público, duplicar o
estado operacional em banco local.

## Assumptions to Validate

- O AAR do gomobile cabe no APK e o `openProxyFileDescriptor` serve um arquivo real no emulador.
- O `.so` Rust pode ser empacotado no módulo do provider e inicializado headless, idempotente.
- `operations/getfile` (2 MiB) ou um export novo suportam os formatos de mídia e Range por backend.
- A decisão de posse do engine (Go in-process × daemon × ponte Go↔Rust) precede o specify da ponte.
