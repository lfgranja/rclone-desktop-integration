# Decision: Entrega do payload Python

- **Slug**: overlay-python-delivery
- **Decided**: 2026-12-10
- **Verdict: go** — para embutir o payload da família Python no binário do app (`include_bytes!`) e instalar da memória ao ativar; o download em runtime permanece **DEFER** com as condições da decisão-mãe.
- **Artifacts reviewed**: intake.md (sim) | research.md (sim) | problem.md (sim) | concept.md (sim)
- **Concept**: `.specify/assessments/overlay-python-delivery/concept.md` (Option A)
- **Delta de**: `overlay-setup-ux` #5 (ADOPT embarcar) e #6 (DEFER baixar); `overlay-integrations` 2a.

## Resposta direta à pergunta do operador

Não é preciso "empacotar Python" no sentido de baixar o runtime: o runtime é dependência do host (`nautilus-python`/`nemo-python`). O que falta entregar é o **script da extensão + 6 ícones (~13 KB)**. Baixar esse script na primeira execução não é necessário e contraria as condições da decisão-mãe #6 (download só com manifesto assinado + chave fixada + hash antes de carregar + necessidade medida; hoje nenhum existe e o release nem publica assets). O caminho mais barato é **embarcar os bytes no próprio binário** e gravá-los quando o usuário ativa a integração — offline, sem root, versionado com o app.

## Matriz de disposições

Legenda: V=viabilidade operacional-local · P=possibilidade/feasibility · D=desejabilidade/value · I=interesse estratégico; notas `A`lta · `M`édia · `B`aixa.

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. Embutir payload no binário (`include_bytes!`) e instalar da memória | ADOPT | A | A | A | A | ~13 KB, offline, sem nova config de bundle; o instalador e os testes já existem. |
| 2. Empacotar como recurso Tauri (`bundle.resources`) | DEFER | A | A | M | A | Alternativa se o payload crescer; hoje adiciona config/caminho de bundle sem ganho. |
| 3. Baixar na primeira execução | DEFER | M | M | B | B | Exige manifesto assinado + chave fixada + hash antes de carregar + razão medida; nenhum existe e o release não publica assets. |
| 4. Subpacote de distro em `/usr/share` | ADAPT | A | A | M | A | O resolver já suporta; complementa o caminho do app, mas é trabalho de empacotamento por distro. |
| 5. Manter manual ("copie o payload") | REJECT | A | A | B | B | Deixa a feature inutilizável e transfere o custo ao usuário. |
| 6. Embutir os 6 ícones junto do script (componente de A) | ADOPT | A | A | A | A | São o payload de emblema; separá-los recria o erro de "payload incompleto". |
| 7. Manter `RCLONE_OVERLAY_PAYLOAD_DIR` como override de dev | ADOPT | A | A | A | A | Não conflita com A; preserva testes e subpacotes. |
| 8. Validação de payload completo/legível (componente de A, adaptada) | ADOPT | A | A | A | A | Com bytes embutidos a completude vira compile-time/testes + integridade na escrita; não há diretório de payload para checar. |
| 9. Infra de manifesto assinado/chave/hash para download | DEFER | B | M | B | M | Só faz sentido se a opção 3 for reaberta; #6 exige hash antes de carregar. |
| 10. Atualizar o payload independentemente do app | REJECT | M | M | B | B | Acopla execução de código no gerenciador a canal mutável; o payload é pequeno e versionado com o app. |

Contagem: ADOPT 4 · ADAPT 1 · DEFER 3 · REJECT 2 (regra ≥8 satisfeita; há rejeições).

## Scorecard

| Criterion | Rating | Justification |
|---|---|---|
| Problem validity | strong | O instalador exige payload e nenhum caminho de distribuição o entrega `[EV]`. |
| Evidence strength | strong (problema) / adequate (mecanismo) | Código/config/workflows locais `[EV]` + docs primárias do Tauri e do nautilus-python `[EXT]` sustentam o problema; os `[NV]` (conteúdo do deb e determinismo de `include_bytes!`) não mudam a disposição, mas limitam a confiança do mecanismo a `adequate`. |
| Value vs. cost of inaction | strong | ~13 KB embutidos fecham a ativação offline; a inação mantém erro fixo e suporte manual. |
| Feasibility / appetite | adequate | O instalador path-based e a escrita atômica existem, mas a API por bytes e o determinismo de `include_bytes!` no CI ainda são `[NV]`; appetite small. |
| Strategic fit | strong | Local-first, sem backend/rede, sem nova chave persistente, sem root. |
| Risk posture | adequate | Acopla atualização do payload ao release; o gate de crash/loop da 2a (Python no processo do Nautilus) segue `[NV]` e não é fechado por este delta. |

## Verdict & Rationale

**Verdict: go para a Opção A** (embutir script + ícones no binário e instalar da memória), mantendo D como complemento de empacotamento e C em DEFER. A decisão responde à pergunta: não precisamos baixar o script na primeira execução; precisamos **entregá-lo junto do app**. O download continua possível no futuro apenas com manifesto assinado, chave fixada, hash antes de carregar e necessidade medida — nada disso está no escopo.

## Handoff (mínimo)

- **Problema**: payload exigido pelo instalador não é entregue por nenhum canal.
- **Conceito**: A — `include_bytes!` do `.py` + 6 SVGs; instalar da memória nos três diretórios por usuário + hicolor; remover idem.
- **Dentro**: refatorar o instalador para aceitar bytes, manter atomicidade/rollback/idempotência, override por env, testes (incl. payload embutido completo e remoção).
- **Fora**: download/assinatura, recursos Tauri, subpacote de distro (ciclo próprio), Flatpak/AppImage, Windows/macOS, loader do host, e o gate de crash/loop da 2a (segue `[NV]`).
- **Sucesso**: deb/dev ativam a família Python offline; arquivos presentes; Nemo pinta (prova do ciclo 085); remoção limpa.
- **Unknowns carregados**: conteúdo do deb atual `[NV]`; determinismo de `include_bytes!` no CI `[NV]`; carregamento em Nemo/Caja `[NV]`; **precedência** embutido vs `RCLONE_OVERLAY_PAYLOAD_DIR` vs `/usr/share` a definir no specify; completude do payload in-memory vira compile-time/testes.

## Auditoria lexical

- `Verdict:` presente e uniforme; `Concept:` declarado; `Artifacts reviewed:` completo.
- Trava: Problem validity `strong` · Evidence strength `strong` · `Recommended option ≠ none` (A).
- Nenhum `strong` sustentado só por `[NV]`/`[INF]`; `[NV]` residual não carrega a disposição.
- Contagem DEFER/AVOID/REJECT registrada (3 DEFER, 2 REJECT).
- Menção a specify com R1 ao lado: sim — o Handoff registra “a definir no specify”; o specify só roda com gatilho do operador e citando este `decision.md` como R1.
