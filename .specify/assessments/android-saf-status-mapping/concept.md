# Concept — opções de apresentação e ponte

## A. Apresentação do estado no documento

| Opção | O que o cliente vê | Fidelidade aos 10 estados + % | Universalidade | Complexidade |
|---|---|---|---|---|
| **A1. Só padrão** | `SUMMARY` textual + `FLAG_PARTIAL` | perde estado fino (só texto) | alta (todo picker mostra) | baixa |
| **A2. Padrão + colunas customizadas** | `SUMMARY` + `mdmv_state`, `mdmv_percentage`, `mdmv_observed_at`, `mdmv_stale` | total (ida-e-volta) | alta no resumo; custom só para clientes do próprio provider | média |
| **A3. Árvore virtual por estado** | diretórios “Remoto”, “Enviando”… | total | alta | alta, UX ruim (duplica entradas, quebra “abrir”) |
| **A4. Estado no nome** | prefixo/sufixo no `DISPLAY_NAME` | textual | alta | baixa, porém **muda o nome do arquivo** e quebra abertura/salvamento |

**Escolha de desenho**: A2. `SUMMARY` é a face humana (ex.: `Remoto`, `Enviando 75%`,
`Em cache`); as colunas customizadas são a face de máquina que o `proptest` prova sem perda.
A1 é o fallback quando o cliente ignora extras; A3/A4 rejeitados por UX/integridade do nome.

## B. Ponte de estado

| Opção | Prós | Contras |
|---|---|---|
| **B1. JNI (`StatusBridge.kt` ↔ `android/status_bridge.rs`)** | in-process, sem servidor; segue os paths do `plan.md` | marshalling e fronteira de segurança Rust↔JVM |
| **B2. Socket Unix (broker)** | padrão já shipped no desktop; testável | mais uma superfície de servidor no Android |
| **B3. `ContentProvider.call`** | API Android nativa | direção invertida; acopla o núcleo ao Android |

**Escolha de desenho**: B1 (JNI) como primário, com B2 como plano B documentado se o JNI
se mostrar frágil no emulador. O provider nunca fala com rclone direto; ele lê a porta
`StatusSource` pelo bridge (invariante 1).

## C. Roots

| Opção | Prós | Contras |
|---|---|---|
| **C1. Um root por remote** | navegação natural “meus remotes”; casa com remotes da GUI | mais roots para muitos remotes |
| **C2. Root único “rclone”** | simples | agrupa tudo; menos descoberta |
| **C3. Root por estado** | estado sempre visível | duplica arquivos e não é um seletor de arquivos |

**Escolha de desenho**: C1, com `COLUMN_TITLE` = nome do remote e um root especial somente se
algum caso exigir. O root id deriva do nome estável do remote em `RemoteConfig.name` (o mesmo que a GUI lista), não de índice transitório de UI.

## D. Abertura (`openDocument`)

| Opção | Comportamento |
|---|---|
| **D1. Só cache** | `LocalAvailable`/`PendingUpload`/`Uploading` abrem; `Partial`, `RemoteOnly` e estados sem bytes locais devolvem erro legível (“abra pelo app para baixar”) — `FLAG_PARTIAL` marca o incompleto, que o picker não abre |
| **D2. Download sob demanda** | provider aciona o rclone e espera; depende de primitiva de download por arquivo |

**Escolha de desenho**: D1 nesta fatia (read-only, sem primitiva nova); D2 só com primitiva upstream provada.
