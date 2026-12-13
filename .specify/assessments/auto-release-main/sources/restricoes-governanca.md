# Restrições de governança — release automático a cada merge em `main`?

- **Eixo**: research evidence (axis owner) — evidência apenas; sem veredito, sem artefato canônico.
- **Pergunta decisória**: o que constituição R7, topologia de promoção Tier-4, regra de sync de versão e semântica SemVer alpha exigem ou proíbem sobre releases automáticos a cada merge em `main`.
- **Data da leitura**: 2026-12-13.
- **Família (mesma-HQ)**: todas as fontes locais são da mesma família MDMV HQ — worktree do satélite `rclone-desktop-integration`, `/home/luis/development/MDMV/documentos/` (padrões HQ) e constituição HQ em `/home/luis/development/MDMV/.specify/memory/constitution.md`. Leitura local por caminho absoluto é primária. Única fonte externa: `https://semver.org/lang/pt-BR/` (https sanitizado, fetch direto).
- **Selos**: `[EV]` = lido diretamente no arquivo primário nesta research (com `file:line`); `[EV-mirror]` = evidência registrada por terceiro em `STATE.md` (run IDs/datas citados), não reexecutada por este subagente; `[MT]` = divergência de texto entre fontes; `[NV]` = não verificado / lacuna; `[INF]` = inferência deste eixo, confiança declarada. Confiança: alta/média/baixa por afirmação.

## 1. Constituição local — R4 antes de R7; R7 exige SemVer + changelog FR/T/bug + rollback + comunicação

Fonte: `/home/luis/development/MDMV/projetos/rclone-desktop-integration/.specify/queue/worktrees/auto-release-main/.specify/memory/constitution.md` `[EV]` alta.

- Fluxo SDD sem pular portaria; `release` depende de `validate` aprovado; violar MUST é CRITICAL (`constitution.md:32`).
- Gates explícitos: **R4 exige `validate.md` aprovado antes de R7**; **R7 exige SemVer, changelog ligando FR/T/bug, rollback e comunicação** (`constitution.md:34`).
- `[EV]` exige comando, saída e data; `[NV]` nunca vira `[EV]` por inferência (`constitution.md:76`).
- Emendas exigem PR no satélite, versão SemVer, changelog e revisão de conformidade; violação de MUST exige ajustar artefatos, nunca diluir a regra (`constitution.md:82`). Nenhum agente aprova a própria saída (`constitution.md:82`).

Constituição HQ (mesma redação R4/R7) em `/home/luis/development/MDMV/.specify/memory/constitution.md:41` `[EV]` alta: `validate` aprovado é obrigatório antes de `release`; `release` com SemVer, changelog vinculando IDs FR/T/bug, plano de rollback e comunicação.

**Leitura para o eixo** `[INF]` confiança alta: R7 não é “tag + asset”. É uma portaria posterior a R4, com quatro conteúdos nomeados. Uma automação que publique sem que `validate.md` aprovado, changelog FR/T/bug, rollback e comunicação já existam para aquele head/escopo tensiona o texto tal como está escrito — salvo se esses artefatos forem produzidos deterministicamente *antes* do merge que dispara a publicação (questão em aberto, ver §6).

## 2. Padrão local de artefato de release (`.specify/releases/<slug>/release.md`)

Obs.: não há `specs/*/release.md` nesta árvore; o padrão vive em `.specify/releases/` `[EV]` alta (glob sem resultado em `specs/**/release.md`; três registros em `.specify/releases/*/release.md` lidos).

### 2.1 Registro já emitido (overlay-python-delivery)

`.specify/releases/overlay-python-delivery/release.md` `[EV]` alta:

- Versão `0.0.2-alpha` (pré-release; bump em `tauri.conf.json` + `Cargo.toml`/`Cargo.lock`) (`:4`); status **R7 emitido** (ciclo 090) — tag e GitHub Release criadas pelo `release.yml` **no merge de promoção em `main` pelo SWE; o agente não mescla `main` nem publica** (`:6`).
- Tabela pré-release R1/R3/R4/R6/gate/SemVer-changelog/labs (`:10-18`); R4 **aprovado com ressalvas** no escopo 003 (`:14`); changelog ligando FR-001..FR-008 (`:17`).
- Seções próprias de rollback (`:27-29`) e comunicação via PRs/escalonamento ao SWE (`:31-33`).

### 2.2 Registros não emitidos (mesma estrutura, trava explícita)

- `design-system/release.md:31-33` `[EV]`: “R7 não emitido. A release depende de R4 aprovado, gate verde no head exato, SemVer/changelog ligando FR/T/bug, rollback e comunicação — e de decisão humana.”
- `rclone-desktop-integration/release.md:17` `[EV]`: R4 pendente, nenhuma decisão inferida; `:86-87` comunicação só após capturas em `evidence.md`, decisão R4 em `validate.md` e atualização de `planned` para `released`; `:90-104` lista “Antes de R7 virar `released`” (implementar, R6, RED, gates, `evidence.md`/`validate.md`, decisão do orquestrador, autorização remota).

**Padrão** `[INF]` confiança alta: release aqui = registro por escopo/slug, com pré-condições portaria a portaria, rollback escrito e comunicação nomeada — não um efeito colateral de push. O workflow apenas executa tag/asset quando o merge de promoção humano acontece sobre um registro já emitido/planejado.

## 3. Política de release do repo — deploy = release; merge humano dispara workflow; critérios pré-promoção

Fonte: `docs/governance/release-policy.md` (worktree) `[EV]` alta.

- “Para este projeto, **deploy = RELEASE**. … promover `main` significa publicar uma release versionada” (`release-policy.md:5`).
- Esquema `MAJOR.MINOR.PATCH[-PRERELEASE]`, faixa `0.0.1-alpha` até `0.99.99-rc99` (incrementos graduais); progressão `0.0.1-alpha → 0.0.1-alpha.1 → 0.0.1-beta.1 → 0.0.1-rc.1 → 0.0.1`; com `MAJOR=0`, API/contrato não estável (`:9-12`).
- Fonte canônica `tauri.conf.json`; `Cargo.toml` deve espelhar (`:16-17`).
- Gatilho: merge/push em `main` dispara `release.yml`; workflow cria tag `v<version>` e GitHub Release (idempotente, não falha se já existir) (`:21-22`). “Merge em `main` é decisão humana (SWE). Agentes não mesclam `main`” (`:23`).
- Critérios mínimos **antes de promover**: PR `dev -> main` com CI `verify.sh` GREEN no head exato; evidência de validação/roteiro e ACR sem blockers; **“R7 (quando aplicável)”**: `.specify/releases/<slug>/release.md` com SemVer + changelog (IDs FR/T/bug) + rollback + comunicação (`:27-29`).
- Rollback: reverter merge em `main` e publicar nova release incremental corretiva (**não reutilizar tag**) (`:33`).

Tensões internas `[MT]` confiança alta: (a) “quando aplicável” em `:29` deixa sem texto quais releases dispensam R7 — constituição `:34` não traz essa ressalva; (b) `release-policy.md:21-22` trata push em `main` como gatilho de criação, mas o workflow vigente só cria quando a versão em `tauri.conf.json` mudou para uma tag ainda sem `.deb` (ver §5) — promoção sem bump é no-op, não release nova.

## 4. Sync de versão (regra vigente) e dívidas ADR 0007 sobre pins/versões

- `AGENTS.md:47` (worktree) `[EV]` alta: “Version lives in two places that must move together: `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json` (`release.yml` tags from `tauri.conf.json` only).”
- Estado lido: `apps/desktop/src-tauri/tauri.conf.json:4` = `0.0.3-alpha`; `apps/desktop/src-tauri/Cargo.toml:5` = `0.0.3-alpha` `[EV]` alta. Na prática histórica o lock acompanha: ciclo 092 sincronizou `tauri.conf.json`/`Cargo.toml`/`Cargo.lock` + `CHANGELOG.md` (`STATE.md:125`, crawl `[EV-mirror]`) e ciclo 090 idem (`STATE.md:142` `[EV-mirror]`).
- ADR 0007, dívida 5 (`docs/adr/0007-desvios-da-stack.md:36`) `[EV]` alta: “Necessidade dos pins exatos (`=`) do Tauri não está registrada — só a disciplina de sincronia”; gatilho: registrar evidência ou trocar para caret em ciclo de toolchain. A seção Evidência repete pins exatos como `[NV]` (`:58`).
- Nenhuma linha da ADR 0007 trata de bump automático, cocogitto ou release-pls `[EV]` alta (leitura integral do arquivo, 62 linhas). Item 6 da decisão (`:25`): nenhum item fora da stack entra sem necessidade ancorada em fonte datada + gatilho de revisão **nesta ADR** (emenda, não prosa solta) `[EV]` alta.

**Leitura** `[INF]` confiança média: a disciplina vigente é manual e tripla (conf + Cargo + lock, mais CHANGELOG). Um bumpador automático precisa manter os três (+ changelog) em lockstep **antes** do merge humano, ou o merge humano aprova código cuja versão/notas ainda serão escolhidas depois dele. Adicionar ferramenta nova de release também colide com o item 6 da ADR 0007 até emenda registrada — afirmação de enquadramento, não decisão `[INF]`.

## 5. Workflow vigente e racional do gate de asset (ciclo 092)

Fonte: `.github/workflows/release.yml` + `STATE.md` `[EV]`/`[EV-mirror]`.

- Gatilho: `push` em `main` + `workflow_dispatch` (`release.yml:3-6`); lê versão **só** de `tauri.conf.json` e monta `tag=v$VERSION` (`:26-31`).
- Racional 092 nos comentários (`:33-38`): gatear pela **presença do asset**, não pela mera existência da release — release sem `.deb` (falha anterior ou workflow pré-092) ainda precisa de build; rerun recupera em vez de no-opar numa release vazia; build **antes** da criação, para falha de build nunca deixar release vazia.
- Se já existe `.deb` no tag: `needed=false` e o restante é pulado (`:39-55`, etapas `if: needed == 'true'`).
- Steps de build espelham o deb provado em `ci.yml` para a release nascer com `.deb` (`:75-77`); nota de recuperação (`:134-136`): rerun do próprio run (mesmo SHA); push novo com versão inalterada faria upload do seu `.deb` sobre a release do tag antigo (`--clobber` em `:166`).
- Criação: flag prerelease para `*-alpha*|*-beta*|*-rc*`; notas genéricas “Release $TAG (automated on main). See PRs merged into dev/main for evidence” (`:149-157`).
- STATE ciclo 092 (`STATE.md:121-125`) `[EV-mirror]` alta: decisão registrada — release nascia sem assets (deb só como artifact efêmero de CI); DoD = gate por asset + build antes de criar + `gh release upload --clobber`; versão `0.0.3-alpha` sincronizada nos três arquivos + CHANGELOG ligando correção 091; asset real só `[EV]` após merge de promoção do SWE (dispatch a partir de `dev` deliberadamente não usado). Ciclo 093 (`STATE.md:116`) `[EV-mirror]`: `v0.0.3-alpha` criada **com** `.deb` de 3.500.854 B — primeira prova real do workflow 092.
- Comportamento observado em promoções sem bump: `release.yml` no-op rápido (~9–20 s, sem bump, sem tag nova) em #436/#443/#447/#451/#455/#459 (`STATE.md:3,10,17,24,31,38`) `[EV-mirror]` média-alta (registro STATE, não reexecução deste eixo).

**Fato para o eixo** `[EV]` alta: hoje, merge em `main` **não** gera release nova por si só — gera no máximo a completude do asset do tag já versionado no código. Bump é ato prévio, humano, nos arquivos de versão.

## 6. Promoção `dev → main` (Tier-4) — merge humano é o portão; produção automática só depois dele

Fontes HQ (mesma família) `[EV]` alta:

### 6.1 `padrao-autonomia-merge-dev.md`

`/home/luis/development/MDMV/documentos/padrao-autonomia-merge-dev.md`:

- Regra 3 (`:15`): “Somente o merge `dev → main` é human-gated (SE/factory) e, após executado, **deve disparar deploy em PRODUÇÃO automaticamente** pelo CI/CD.”
- Regra 2 (`:14`): CI/CD deve disparar STAGING automaticamente em push `dev` (sem autorização por merge) — o par staging/produção é o desenho normativo.
- Regra 4 (`:16`): limite absoluto do agente — nunca alterar proteção de branch, baseline/policy, required checks ou **workflows**; nunca force-push; nunca relaxar check.
- Pré-condições incluem CI/CD com staging em `dev` e produção em merge `dev→main` “configurado pelo dono do repo, não pelo agente” (`:26`).
- Passos (`:34-35`): push em `dev` dispara STAGING; validar STAGING; só então abrir `dev→main`, reconferir invariante, aguardar merge humano; após o merge humano, PRODUÇÃO automática + reconciliação `main→dev` no mesmo ciclo.
- Anti-padrão (`:44`): “Executar merge `dev → main` ou disparar deploy em PRODUÇÃO por agente.”
- Relação com topologia (`:48`): merge em `main` permanece proibido ao agente; autonomia vale só para `dev` com gates + roteiro + ACR.

### 6.2 `padrao-topologia-git-dev-main.md`

`/home/luis/development/MDMV/documentos/padrao-topologia-git-dev-main.md`:

- Status (`:3`): normativo; não substitui constituição local, portaria SDD nem regra Tier 4; em conflito vence a constituição do repo; não autoriza merge/auto-merge por agente nem alteração de proteção.
- Pós-promoção obrigatória (`:47`): após cada merge `dev→main` por humano, reconciliar `main→dev` no mesmo ciclo (PR + merge humano) e **registrar na evidência de release**: SHA de `main`, SHA resultante de `dev`, run IDs no head exato.
- Limites do agente/Tier 4 (`:51`): agente prepara branch/commit/PR/evidência e verifica gates; **nunca** mescla (inclusive auto-merge) nem dispara para branch protegida; humanos decidem e executam merges.
- Checklist (`:72-74`): merge `dev→main` por humano; reconciliação no mesmo ciclo; SHAs/run IDs como `[EV]` na PR/release.

### 6.3 Síntese evidencial para NC-2 (sem decidir)

- Os dois padrões tratam o **merge humano `dev→main` como o ato de portão**, e **exigem** publicação/produção automática *depois* dele (`padrao-autonomia:15,35`; `release-policy.md:5,21-23`) `[EV]` alta. Nesse desenho, automação pós-merge não substitui o portão — ela o pressupõe.
- O que os textos **não** autorizam é: agente mesclar `main`, agente disparar produção manualmente, ou alterar workflows/proteção/baseline (`padrao-autonomia:16,26,44`; `padrao-topologia:51`) `[EV]` alta.
- Lacuna textual `[NV]` média: nenhum dos três textos (constituições, padrões HQ, release-policy) diz se a **escolha do número de versão e das notas** precisa estar contida no head que o humano mescla, ou pode ser decidida por máquina depois do merge. A prática vigente (§5) coloca o bump no código antes do merge; o texto não o impõe em frase própria.

## 7. SemVer (autoridade externa) — itens 3, 4, 9 e FAQ 0.y.z

Fonte: `https://semver.org/lang/pt-BR/` (fetch 2026-12-13, sanitizado https) `[EV]` alta para o texto; aplicação ao projeto `[INF]` indicada.

- Item 3: uma vez lançado, o conteúdo da versão **NÃO DEVE** ser modificado; modificação exige nova versão.
- Item 4: no início, `MAJOR=0` (`0.y.z`); **qualquer coisa PODE mudar a qualquer momento**; API pública NÃO DEVE ser considerada estável.
- Item 9: versão pré-lançamento (hífen + identificadores) tem **precedência inferior** à versão normal associada e indica versão **instável**, que pode não satisfazer os requisitos de compatibilidade pretendidos. Precedência entre pré-lançamentos compara identificadores até a primeira diferença; ex.: `1.0.0-alpha < 1.0.0-alpha.1 < 1.0.0-alpha.beta < 1.0.0-beta < … < 1.0.0-rc.1 < 1.0.0` (item 12.3).
- FAQ 0.y.z: “começar em 0.1.0 e … incrementar a uma versão ‘menor’ em cada lançamento subsequente” (tradução pt-BR da página).

Aplicação mínima ao trilho alpha do projeto `[INF]` confiança alta (texto) / média (enquadramento):

- “Bump acompanhando”, no mínimo, significa: **cada release publicada carrega versão distinta e de precedência maior que a anterior**, sem reutilizar nem mutar tag lançada (item 3). Para `0.0.3-alpha`, precedências maiores incluem `0.0.3-alpha.1` e `0.0.4-alpha` — o SemVer não fixa qual componente sobe em `0.y.z`.
- O FAQ sugere MINOR por lançamento em `0.y.z`, mas a política local já desvia para incrementos graduais de PATCH/pré-release (`release-policy.md:10-12`: `0.0.1-alpha → alpha.1 → beta.1 → rc.1 → 0.0.1`; histórico real `0.0.2-alpha → 0.0.3-alpha` em `CHANGELOG.md:3-9`) — divergência FAQ-vs-política local registrada como `[MT]` baixa gravidade: a fonte normativa do repo é a constituição/política local, não o FAQ.
- Alpha é, por definição SemVer item 9, instável e de precedência menor que a release normal associada — ou seja, publicar alpha a cada merge não confere estabilidade; confere apenas identidade versionada de um artefato instável.

## 8. NC-2 — destino sugerido (apenas destino, sem decisão)

- **NC-2** (`intake.md:36`): release automático pós-merge convive com a promoção `dev→main` humana-gated ou a substitui como ponto de decisão?
- **Destino sugerido**: `decision.md` deste assess (portaria R1), com cópia consequencial para `docs/governance/release-policy.md` caso a adoção mude gatilho/critérios — é lá que hoje vivem “merge em `main` é decisão humana” + critérios pré-promoção (`release-policy.md:21-29`) `[INF]` confiança alta quanto ao destino; mérito fica para a síntese.
- Base evidencial que a decisão deverá enfrentar: automação pós-merge é **exigida** pelos padrões HQ quando disparada pelo merge humano (`padrao-autonomia:15,35`), mas R7+R4 (`constitution.md:32,34`) e o padrão de artefato (§2) exigem registro prévio por escopo. Se a escolha do bump/notas ocorrer depois do merge, esse ponto é o que precisa de texto novo — hoje `[NV]` (§6.3).

## 9. Evidence Against the Idea — por que release a cada merge tensiona R7/Tier-4 como escritos

1. **R4 antes de R7, sempre**: constituição local/HQ (`constitution.md:32,34` / HQ `:41`) `[EV]`. Merge em `main` que absorve reconciliação, docs ou escopo sem `validate.md` aprovado publicaria release antes da portaria R4 — o padrão de artefato (§2.2) trava exatamente nisso.
2. **Changelog FR/T/bug por release**: R7 exige vínculo FR/T/bug (`constitution.md:34`; `release-policy.md:29`) `[EV]`. Release por merge literal incluiria merges sem FR/T (reconciliação `main→dev` no mesmo ciclo é obrigatória, `padrao-topologia:47` `[EV]`) — changelog plausível para esses merges não decorre do texto vigente; lacuna vira NC-1, mas o ônus textual é contra “todo merge”.
3. **Bump fora do head mesclado**: prática e regra de sync colocam versão+changelog no código antes do merge (`AGENTS.md:47`; `release-policy.md:16-17`; ciclo 092 `STATE.md:125`) `[EV]/[EV-mirror]`. Bumpador pós-merge significa que o humano aprovou SHA/portas/código, mas não número/notas/rollback daquela release; ou, se commitar em `main`, cria segundo push/publicação fora do ato humano — nenhum texto autoriza esse segundo ato `[NV]` (§6.3).
4. **Tier-4 e workflows**: mudar gatilho de release é mudar workflow/policy. Padrões HQ vedam ao agente alterar workflows/proteção/baseline e exigem CI de produção “configurado pelo dono do repo, não pelo agente” (`padrao-autonomia:16,26`) `[EV]`; mudança de policy é ato humano por desenho — automação nova não pode nascer de PR de agente sem esse portão prévio (enquadramento `[INF]` média).
5. **Reuso/mutação de tag**: SemVer item 3 proíbe modificar conteúdo de versão lançada; política local manda nova release incremental corretiva, nunca reusar tag (`release-policy.md:33`) `[EV]`. O workflow atual já carrega o risco `--clobber` sobre tag antigo em push com versão inalterada (`release.yml:134-136,166`) `[EV]` — multiplicar releases por merge amplia a superfície desse risco se o bump falhar/atrasar um push.
6. **Rollback em loop**: rollback vigente = reverter merge em `main` + release corretiva nova (`release-policy.md:33`; artefatos §2.1 `:27-29`) `[EV]`. Se todo merge gera release, o merge de rollback também gera — versão queimada e cadeia de tags sobre conteúdo revertido, sem texto que discipline essa recursão `[INF]` média.
7. **Ferramenta nova sem registro**: cocogitto/release-pls não constam da ADR 0007; item 6 da ADR exige emenda com necessidade datada + gatilho antes de item fora da stack existir (`0007:25`) `[EV]`. Adotá-los por prosa de workflow violaria a forma de registro, ainda que o mérito fosse bom.
8. **Notas/comunicação genéricas**: o workflow atual publica nota única “See PRs merged…” (`release.yml:156`) `[EV]` — suficiente para asset de tag pré-versionada, insuficiente como “comunicação” R7 por escopo (§2) se cada merge virar release formal `[INF]` confiança alta.

## 10. O que as regras não proíbem (contraponto evidencial, sem decidir)

- Publicação automática **disparada pelo merge humano** `dev→main` é o desenho normativo HQ (`padrao-autonomia:15,35`) e local (`release-policy.md:5,21-23`) `[EV]` alta — não é automação “sem humano”; o humano é o gatilho.
- Em `0.y.z` alpha, SemVer não impõe MINOR/PATCH específico por lançamento (item 4 + FAQ vs política local `[MT]`) `[EV]/[INF]` — nada no SemVer proíbe release frequente; ele proíbe mutar/reusar versão lançada e manda tratar alpha como instável.

## 11. Lacunas `[NV]`

- Se “cada merge” inclui reconciliações/docs — NC-1 (`intake.md:35`), fora deste eixo.
- Se bump automático consegue manter conf+Cargo+lock+CHANGELOG em sincronia sem novo commit em `main` — NC-3 (`intake.md:37`), eixo técnico.
- Qualquer afirmação sobre comportamento futuro de cocogitto/release-pls — não investigada neste eixo (governança apenas).
