# Define: Integrações de overlay e estado no gerenciador de arquivos

- **Slug**: overlay-integrations
- **Stage**: define (após `intake.md`/`research.md`; antes de `shape.md`/`decide.md`)
- **Inputs**: `[EV]` `specs/001-rclone-desktop-integration/spec.md` (FR-001, FR-004–FR-007, FR-012–FR-015, FR-020–FR-021; SC-001–SC-003, SC-007), constituição v1.3.0, baseline local de código; `[EXT]` frentes de pesquisa consolidadas em `research.md`.

## Problema (uma frase)

O usuário que vive no gerenciador de arquivos não enxerga o estado canônico que o painel já conhece; cada plataforma oferece um mecanismo de pintura diferente, com custo de instalação/manutenção muito diferente — e o mecanismo errado (consulta síncrona por arquivo, sync root alheio, HKLM, appex paga) destrói desempenho, segurança ou o modelo open-source sem backend.

## Quem usa, em que ordem

Ordem de prioridade do operador (não negociável neste assess):

1. **Dolphin (KDE)** — primeiro porque tende a per-user sem admin (hipótese a confirmar no spike; packaging por usuário é `[NV]`) e tem mecanismo público de produção (`KOverlayIconPlugin`) com precedentes open-source diretos (Nextcloud/Insync).
2. **Demais gerenciadores Linux** — Nautilus/Nemo/Caja primeiro (API dinâmica real); Thunar/PCManFM(-Qt) depois, como fallback honesto.
3. **Windows Explorer** — mercado grande, mas overlay clássico é HKLM/in-process com 11 slots disputados; CFAPI é outro produto.
4. **macOS Finder** — FinderSync é a única via para pasta existente, mas custa US$ 99/ano perpétuo + QA por versão.
5. **Android** — não é overlay: é provedor de documentos (SAF), story P4 separada, depois que o desktop estabilizar.
6. **iOS** — por último e, nas condições atuais, fora: distribuição sem backend é inviável.

## Goals (resultados observáveis)

- **G1 — Paridade onde é viável**: para o mesmo path gerenciado, o emblema no gerenciador converge para o mesmo estado canônico do painel em ≤5 s (p95), sem abrir o painel (FR-005, SC-001/SC-003). Onde o mecanismo não sustenta isso a custo aceitável, a plataforma entra em degradação explícita (FR-007), sem fingir suporte.
- **G2 — Custo de pintura constante**: nenhuma consulta à fonte de estado, rede, spawn ou escrita de arquivo é disparada por pintura do gerenciador; a resposta vem de uma projeção pré-computada, com *short-circuit* O(1) fora dos roots (FR-001, FR-004, FR-006).
- **G3 — Frescor honesto**: projeção vencida, socket ausente ou fonte indisponível ⇒ sem emblema (NOP) ou `Unavailable` explícito; nunca estado antigo com aparência de atual (constituição VII; `current_state_as_of`).
- **G4 — Escopo exato**: zero emblema e zero consulta para path fora do mount; symlink só conta se o destino estiver dentro do mount (FR-014/FR-015). O filtro vive na projeção construída pelo domínio, não na extensão.
- **G5 — Instalação proporcional**: Linux por usuário, sem root para a extensão; Windows/macOS/iOS não podem rebaixar (HKLM, notarização paga) o produto inteiro sem decisão própria (sponsor/patrocínio), registrada fora deste assess.

## Non-goals (explicitamente fora)

- **Não virar sync engine**: sem CFAPI, File Provider, WinFsp/FUSE próprio, placeholders, hidratação ou callbacks permanentes de transferência. O app continua observador read-only de um mount que é do rclone.
- **Sem daemon permanente novo**: o spike assume o app em execução como pré-condição declarada; um serviço/login-item residente é decisão futura separada (precedentes o têm, mas ele muda suporte, updates e superfície de ataque).
- **Sem extensão falando com o RC**: nada de parse de contrato, credencial ou config do rclone dentro de Explorer/Finder/Dolphin/Nautilus. A única fonte continua sendo `StatusSource`.
- **Sem estado persistido novo**: a projeção é derivada, efêmera e descartável; `Preference` continua com as 6 chaves e o arquivo `0600`. Qualquer transporte que precise sobreviver ao processo exige ADR próprio (ver `shape.md`).
- **Sem percentual no ícone (no piloto)**: handlers de overlay pintam um emblema discreto; “40%” continua sendo do painel/tooltip. `OverlayCapabilities.percentage` só vira `true` onde a plataforma provar renderização textual.
- **Sem prometer as 9 distinções em todos os shells**: o piloto usa um vocabulário visual menor que os 10 estados canônicos (ver mapeamento em `shape.md`); a verdade completa continua no painel. Se um shell não distingue `Partial` de `RemoteOnly`, isso é limitação declarada, não bug silencioso.
- **Sem tocar a GUI, o RC ou o modelo canônico**: este assess não muda `BadgeKind`, portas nem o polling de 2 s; ele define a projeção que os consome.
- **Sem marcar tarefas, sem aprovar R4/R7, sem release**: T020–T026/T033–T036 seguem como estão até `[EV]` por tarefa.

## Restrições herdadas (não são opções)

| Restrição | Fonte | Consequência para overlays |
|---|---|---|
| Fonte única de estado; apresentação nunca lê RC/config direto | FR-001; constituição VI | Extensões leem **projeção**, nunca RC |
| Sem chamada síncrona à origem no caminho de interação/pintura | FR-004; constituição “desempenho” | Cache + push; miss assíncrono *single-flight* |
| ≤1 consulta/50 visíveis; ≤4 por ciclo em 10k/200; p95 ≤5 s | FR-006/FR-022; SC-001/SC-007 | Projeção nasce do poll já coalescido; pintura não emite consulta |
| Fora do mount ⇒ `Unmanaged`: sem consulta, sem emblema; symlink validado | FR-014/FR-015; constituição VII | Só paths presentes na projeção podem ter emblema |
| Segredos fora de log/erro/DTO/IPC; `0o600` | FR-012/FR-013; constituição VIII | Projeção sem credencial/remote/config; arquivo runtime `0600` |
| Contrato trocável fork/upstream sem mudar apresentação | FR-008/FR-009; SC-004 | Projeção consome `PathStatus` canônico; formato do fio é invisível aqui |
| Plataforma sem mecanismo ⇒ painel segue, usuário é informado | FR-007 | `OverlaySupport.available=false` continua sendo estado honesto e suportado |

## Critérios de aceite do primeiro spike (Dolphin)

O spike só “passa” — e só então autoriza discutir produto — se demonstrar, com evidência datada `[EV]`, **todos** os itens:

1. **Instalação per-user sem root** em pelo menos duas distros KDE reais (p.ex. instalação limpa em usuário sem privilégio), com o plugin carregando após reiniciar o Dolphin — ou a prova documentada de que depende de pacote de sistema/`QT_PLUGIN_PATH` fora do nosso controle `[NV]` até lá.
2. **Coexistência**: com `dolphin-plugins` instalado (Dropbox/Nextcloud ativos), os emblemas deste app aparecem nos paths gerenciados sem sombrear nem ser sombreados de forma indeterminada; conflito restante é nomeado, não escondido.
3. **Zero síncrono por arquivo**: instrumentação/log do plugin prova que `getOverlays` só faz lookup em cache (0 HTTP, 0 spawn, 0 leitura de snapshot por pintura além de checagem de mtime/hash); mudança de estado chega por invalidação/push, não por re-consulta.
4. **Latência ≤5 s de ponta a ponta**: com o app em execução, flip de estado na fonte → emblema novo no Dolphin, medido em ≥3 repetições (a formal p95/SC-001 completa exige VFS real; o spike prova a metade “projeção→shell”).
5. **Frescor/TTL**: ao fechar o app ou vencer o TTL da projeção, os emblemas somem (NOP); nenhum verde sobrevive à fonte.
6. **Escopo**: path fora do mount e symlink para fora exibem zero emblema; path dentro com estado `Error`/`Uploading` exibe o emblema correspondente.
7. **Desligar/limpar**: `overlay_enabled=false` ou remoção do plugin volta o painel ao aviso FR-007 e não deixa resíduo (arquivo de projeção removido/expirado, plugin fora do caminho de busca).
8. **Custo em pasta grande**: diretório com milhares de entradas não congela o Dolphin (sem regressão perceptível de pintura/rolagem contra o baseline sem plugin) — critério quantitativo (`getOverlays` em µs) registrado na evidência.

Critérios análogos, adaptados por plataforma, valem para qualquer retomada: Nautilus/Nemo/Caja (shim + daemon/projecção, incluindo o risco de crash no processo), Thunar/PCManFM (fallback de metadado, com preservação de emblemas do usuário), Windows/macOS/iOS (incluindo custo recorrente) e Android (SAF em emulador/dispositivo). Nenhum é considerado atendido por analogia com outra plataforma.

## Riscos carregados (aceitos, não resolvidos)

- **Contrato de status pendente** (issue rclone #8779, `[NV]`): a projeção herda a degradação honesta do painel; overlay nenhum pode prometer estado fork real enquanto ele não existir em daemon real.
- **Churn de API dos gerenciadores**: GNOME 43 quebrou widgets (não `InfoProvider`); KDE Plasma 6/KF6 quebrou plugins KF5; macOS quebra a UI de habilitação entre versões. Mitigação: extensão fina e descartável por plataforma, núcleo da projeção único.
- **Processo anfitrião é superfície de crash**: Python no Nautilus e COM no Explorer derrubam o gerenciador junto. Mitigação: têmpera mínima, sem GC/IO/rede no callback, *toggle* de desligamento desde o dia 1.
- **Custos recorrentes de plataforma dona**: US$ 99/ano (Apple), assinatura/HKLM (Windows) e QA por versão podem inviabilizar uma plataforma inteira para um projeto sem receita — decisão econômica explícita em `decide.md`, não surpresa de implementação.

## Perguntas que este `define` deixa para `shape`/`decide`

1. Transporte da projeção: arquivo efêmero observado por *watcher* ou socket persistente servido pelo app? (o spike Dolphin decide com medição)
2. Vocabulário visual do piloto e agregação de pasta: quantos emblemas, com qual precedência?
3. Onde a projeção mora no backend Tauri sem quebrar “cada query constrói `StatusService` novo” e sem novo segredo/IPC inseguro?
4. O que desliga o quê: `overlay_enabled`, toggle de instalação do plugin e ausência do gerenciador são três interruptores distintos — como se combinam no painel (FR-007)?
