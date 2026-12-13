# Decision: Instaladores por plataforma a partir do release único

- **Slug**: platform-installers
- **Decided**: 2026-12-13
- **Verdict**: go
- **Artifacts reviewed**: intake.md ✓ | research.md ✓ | problem.md ✓ | concept.md ✓
- **Concept**: .specify/assessments/platform-installers/concept.md @ 2026-12-13 (Recommended option: A — Matrix incremental, piso honesto)

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | adequate | Fricção F44/Qt e ausência de instaladores são `[EV]` de lab/workflow (ciclos 149–151); demanda externa por este app é `[NV]` — não sustenta `strong`. |
| Evidence strength | adequate | Capacidade/viabilidade em primárias oficiais `[EV]` (Tauri/GitHub) ×3 eixos + runs reais nos ciclos 148–151; demanda segue `[NV]`/`[INF]` e não carrega a fatia estreita (custo ~zero, correção de compat já observada). |
| Value vs. inaction | adequate | Inação mantém plugin quebrado em Qt<6.12 e gate mono-formato cego; valor da fatia A é correção de compatibilidade + canal, não volume provado (rpm ≈1% do deb no upstream `[EV]`). |
| Feasibility / appetite fit | adequate | Option A cabe no appetite medium com primitivas provadas (target rpm + base antiga + matriz F44/F45 `[EV]`); Option B (completa de uma vez) seria `weak` — não é a recomendada. |
| Strategic fit | adequate | Respeita anti-metas (sem conta/telemetria/daemon; merge/release humanos); assinatura paga e larger runners ficam fora da fatia aprovada. |
| Risk posture | adequate | Premortem com 10 modos nomeados, sinal precoce e mitigação existente (oldest-base, install probes, gate por formato); residuais são de venue/custo, tratados por faseamento. |

**Trava do `go` conferida item a item**: ① Problem validity `adequate` ✓ · ② Evidence strength `adequate` ✓ · ③ `Recommended option: A ≠ none` ✓. Nenhum critério repousa só em `[NV]`/`[INF]`: a fricção e as viabilidades repousam em runs/labs `[EV]`; a demanda externa `[NV]` não sustenta nenhum score sozinha e está registrada como risco nomeado com sinais observáveis futuros (eixo demanda, Gaps).

## Matriz de disposições

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. Manter `.deb` amd64 como asset base | ADOPT | A | A | A | A | Já publicado e provado em release real (runs 49048840390/49164671261) — manter. |
| 2. `.rpm` com plugin buildado na base mais antiga suportada (fedora:44) | ADAPT | A | A | M | A | Target rpm do bundler no mesmo job Linux; plugin F44→runtime F45 é forward-compat `[INF]` (lab mediu `ldd` só no host 6.11; validar no specify); o achado `[EV]` é a direção inversa (`Qt_6.12` não carrega em 6.11). |
| 3. AppImage no mesmo job Linux | DEFER | M | A | B | M | Opcional no mesmo build; tamanho (70+MB) e piso glibc a decidir no specify — não bloqueia o rpm. |
| 4. `.exe` Windows (NSIS ou MSI) | DEFER | B | M | M | M | Bundler suporta nos dois sabores `[EV]`, mas o workspace não compila no Windows hoje `[EV]` — portabilidade primeiro, escolha NSIS×MSI na fatia. |
| 5. `.dmg` macOS universal | DEFER | B | M | M | M | Universal exige os 2 targets Rust `[EV]`; broker macOS com falha de causa-raiz `[INF]` e notarização com custo — fatia própria após o fix. |
| 6. `.apk` Android | DEFER | B | B | B | M | Exige projeto P4/SAF inexistente `[EV]`; venue de emulador provada (ciclo 151) não é o produto. |
| 7. Piso Qt/KF = imagem Linux mais antiga suportada | ADAPT | A | A | A | A | Mitigação documentada nas guias deb/rpm/AppImage `[EV]` + matriz F44/F45 executada `[EV]`; piso formal declarado no specify. |
| 8. Gate de release por formato | ADAPT | A | A | A | A | Hoje o gate olha só `.deb` `[EV]`; por formato, rerun reconstrói só o ausente (padrão outputs→artifacts `[EV]`). |

Legenda: V=viabilidade operacional-local · P=possibilidade/feasibility · D=desejabilidade/value (comportamento observado) · I=interesse/porteiro estratégico; A=alta, M=média, B=baixa.

Contagem: 8 itens — ADOPT 1, ADAPT 3, DEFER 4, AVOID 0, REJECT 0.
Divergência DEFER×go (justificativa única): o `go` vale só para o escopo da Option A (itens 1, 2, 7, 8); os DEFER 3–6 ficam fora do escopo aprovado até suas pré-condições (decisão AppImage no specify; portabilidade Windows; fix+assinatura macOS; projeto P4) — mesmo padrão de divergência do assess `max-parity-experience-rclone`.

## Verdict & Rationale

**Verdict: go** — para a **Option A** (matrix incremental com piso honesto): `.rpm` já, buildado na base mais antiga suportada para cobrir Fedora 44 (Qt 6.11) e 45 (Qt 6.12) com um artefato, gate por formato, e `.exe`/`.dmg`/`.apk` como fatias condicionadas nomeadas — não para "um arquivo único universal" (fisicamente inexistente entre sistemas: cada formato é um contêiner do seu SO; "universal" no Tauri é modo de build macOS, e o Linux universal é o AppImage opcional). A trava está satisfeita: problema e evidência `adequate` com primárias `[EV]` e runs reais; a demanda externa `[NV]` não carrega a fatia estreita porque o custo dela é ~zero (mesmo job/runner gratuito) e o benefício é a correção de uma incompatibilidade já observada, não volume projetado. As NCs do intake têm destino: NC-1 respondida (fatia = itens 1/2/7/8), NC-2 respondida como estratégia (piso formal no specify), NC-3 adiada com as fatias DEFER (escolha de instalador Win e de universal-vs-matrix no macOS pertence a essas fatias).

## If go — Handoff to `/speckit.specify`

- **Problem**: release só publica `.deb`; Fedora/RPM sem instalador nativo e plugin Dolphin do artefato atual não carrega em Qt <6.12; gate mono-formato cego a formatos futuros.
- **Chosen approach**: Option A — mesmo job Linux gera deb+rpm com plugin buildado na imagem fedora:44 (piso mais antigo), gate de presença por formato, install probes nas duas imagens; AppImage decidido no specify.
- **In scope**: itens 1, 2, 7, 8 (rpm oldest-base, piso declarado, gate por formato, probes de instalação F44/F45).
- **Out of scope**: itens 3–6 como implementação (AppImage só se o specify o aprovar medido; exe/dmg/apk condicionados), assinatura/notarização paga, Flatpak, qualquer mudança de produto além do pipeline de release.
- **Success metrics**: `.rpm` instala limpo em container F44 e F45 com plugin Dolphin carregando nas duas (`ldd` sem `Qt_6.12 not found` no piso); `.deb` inalterado em comportamento; rerun com um formato presente reconstrói só o ausente; nenhum artefato exige pacote manual fora do gerenciador nativo.
- **Carried-forward open questions**: piso formal do binário do app (imagem Ubuntu/Debian mais antiga vs Fedora do plugin — bases distintas hoje); AppImage sim/não e tamanho aceitável; causa-raiz do broker macOS (`sun_path` `[INF]`) e custo de assinatura como pré-condições das fatias DEFER; demanda externa `[NV]` a medir por sinais públicos pós-release.

## Auditoria lexical (§7 do prompt do ciclo)

- `Verdict:` presente e uniforme (EN canônico) ✓ · contagem DEFER/AVOID/REJECT registrada (4/0/0) ✓
- Trava conferida item a item (§5): problem ≥ adequate ✓ · evidence ≥ adequate ✓ · `Recommended option: A ≠ none` ✓
- Nenhum `[NV]` **nem `[INF]`** sustentando `strong` (nenhum `strong` emitido); nenhum critério só-`[NV]`/`[INF]` acima de NC ✓
- `Recommended option: A` (não-`none`) ✓ · `Concept:` declarado ✓ · `Artifacts reviewed:` completo ✓
- Menções a specify com R1 ao lado: este arquivo é o `decision.md` com `Verdict: go`; executar o specify exige gatilho do operador nomeando este assess (R1) — **não executado neste disparo (parada dura no decide)** ✓
