# Decision

- **Slug**: `android-open-document-data-path`
- **Decided**: 2026-12-17
- **Verdict**: `go`
- **Go scope**: `conditional`
- **Conditions**:
  - **C1 (bytes)**: spike no emulador prova `librclone` (gomobile) + `StorageManager.openProxyFileDescriptor` servindo um arquivo real pelo `openDocument`, sem listener, sem mount e sem root; medir AAR/APK e startup.
  - **C2 (ponte)**: o provider inicia sem Activity e inicializa o core de forma lazy/idempotente (JNI in-process; `Unavailable` em falha); se o empacotamento do `.so` ou o init headless não fechar, adotar B3 (socket) por medição, não por preferência.
  - **C3 (engine)**: antes do specify, resolver a posse do engine no Android (librclone in-process × daemon × transporte Go↔Rust) e reavaliar se a ponte Rust é necessária; é proibido duplicar o mapeamento canônico.
- **Artifacts reviewed**: `intake.md` (presente) · `research.md` (presente) · `problem.md` (presente) · `concept.md` (presente).

## Scorecard

| Critério | Valor | Justificativa (1 linha) |
|---|---|---|
| Problem validity | `strong` | FR-020/US4 sem abertura real de arquivo; `openDocument` hoje fail-closed `[EV]`. |
| Evidence strength | `adequate` | Dois research briefs independentes com fontes primárias datadas + fatos locais `[EV]`; sem spike `[NV]`. |
| Value vs cost of inaction | `strong` | Sem isso P4 é só casca de navegação; custo é um AAR + ponte. |
| Feasibility/appetite fit | `adequate` | librclone/gomobile já existe no fork `[EV]`; AAR e init headless são `[NV]`. |
| Strategic fit | `strong` | Único caminho sem mount/root/daemon obrigatório; preserva invariantes. |
| Risk posture | `adequate` | Sandbox do app, sem listener em A1; resíduo em unsafe/JNI e tamanho. |

`Concept: .specify/assessments/android-open-document-data-path/concept.md@2026-12-17`

## Matriz de disposições

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. `openDocument` via librclone + proxy FD | ADAPT | M | A | A | A | Entrega bytes sem mount; custo do AAR a medir. |
| 2. Ponte JNI in-process lazy | ADAPT | M | M | A | M | Único desenho que não arrasta a Activity; lifecycle `[NV]`. |
| 3. Serviço vinculado/foreground | AVOID | B | M | M | B | Bind assíncrono, restrições de FGS e teto de 6 h. |
| 4. Socket Unix como plano B | DEFER | M | A | M | M | Só enquanto o app vive; gatilho = JNI falhar no spike. |
| 5. Endpoint RC novo de leitura | DEFER | M | A | M | B | `operations/getfile` já cobre o essencial; só com daemon. |
| 6. Ler cache do VFS direto | REJECT | B | B | B | B | Layout interno, ranges esparsos; nada popula sem VFS. |
| 7. Não fazer | AVOID | A | A | B | B | FR-020 fica incompleta. |
| 8. Posse do engine (Go × Rust) | DEFER | M | M | A | A | Decisão separada; gatilho = resultado do spike C1. |

V = viabilidade operacional-local · P = possibilidade/feasibility · D = desejabilidade/value · I = interesse/porteiro estratégico; A/M/B = alta/média/baixa.

Mapeamento-padrão: ADAPT selecionadas ⇒ `go`; DEFER com gatilho não vencido ⇒ nota de defer;
AVOID/REJECT ⇒ kill dos itens. O veredito geral é `go` condicional para os itens 1–2, com o item 8
adiado; a divergência é justificada por C3 (o specify da ponte espera a decisão de engine).

## O que não é

Nem `needs-clarification`: as NCs 1–2 foram respondidas com fonte, a NC-3 virou `[NV]` nomeado
com condição e a NC-4 é este veredito.

## Handoff

- Problema: abrir arquivo no SAF e ter estado no Android sem mount/root.
- Conceito recomendado: A1 + B1, condicionado a C1–C3.
- Dentro do escopo: provider read-only, proxy FD, JNI lazy, testes em emulador.
- Fora: mount, root, escrita, sync, servidor público.
- Sucesso: arquivo em cache aberto no emulador sem listener; estado headless coerente.
- Unknowns carregados: AAR/APK, timeout do DocumentsUI, Range por backend, empacotamento do `.so`,
  posse do engine.

## Resolução C3 (2026-12-17, após C1 e carga nativa no device)

**Evidência `[EV]`**: o AAR multi-ABI carregou `libgojni.so` no processo do provider (2201117TY, Android 13, arm64) e `config/listremotes` respondeu 200 via `RcloneRPC` (PR #686). O `librclone` não inicia servidor RC nem instância VFS; `/vfs/file-status` só reporta caminhos de mounts VFS registrados. Evidência de 2026-12-16 registrada em `.specify/validations/real-fork-status-209/evidence.md`: o stock 1.76.1 não expõe o método (404 "method not found"); o pin antigo `0bc433564` era stub e respondia `outside_any_mount` para qualquer path (SUPERSEDED). O mount real do pin correto só respondeu com VFS montado.

**Decisão**:

- **Engine do provider Android = Go in-process (`librclone`)**. A ponte JNI para o núcleo Rust **não** é necessária no provider: o mapeamento canônico já é espelhado e testado em Kotlin (`SafStatusMapper`), com `libs/domain/src/android.rs` como contrato de referência. O núcleo Rust permanece a autoridade do desktop.
- **Status por arquivo no Android = `defer`** com gatilho mensurável: quando o fork expuser uma forma de criar/registrar instância VFS sem mount nativo (ou um método RC de status que não dependa de mount), reabrir. Até lá o provider apresenta `Unmanaged`/`Unavailable` honestamente e **não** finge estado.
- **Abertura de arquivo**: pode usar `operations/getfile` do engine Go (teto de 2 MiB por chamada, offset/count) via `openProxyFileDescriptor`; não depende de status. O gate de abertura não deve exigir estado VFS.

**Consequência para o specify**: `StatusBridge` tende a virar `DataBridge` (bytes/size) sobre `GomobileRpc`; a UI de status Android fica fora até o gatilho. Sem duplicar o mapeamento canônico: o contrato Rust é a referência e o Kotlin é o espelho testado.

**Matriz C3**: item 8 (posse do engine) era `DEFER`; com a evidência passa a `ADAPT` para Go in-process no provider, e o status vira `DEFER` com gatilho. V = M (cabe no provider), P = A (carregou no device), D = A (abrir arquivo), I = A; o status é item separado, deferido.
