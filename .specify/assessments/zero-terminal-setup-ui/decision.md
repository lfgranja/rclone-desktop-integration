# Decision: ZERO terminal na instalação/configuração do rcloneDI

- **Slug**: zero-terminal-setup-ui
- **Decided**: 2026-12-15
- **Verdict**: go
- **Artifacts reviewed**: intake.md (sim) | research.md (sim) | problem.md (sim) | concept.md (sim)
- **Concept**: .specify/assessments/zero-terminal-setup-ui/concept.md@2026-12-15

## Scorecard

| Criterion | Rating | Justification |
|---|---|---|
| Problem validity | adequate | Fricção determinística `[EV]` (≥4 toques de terminal por first-run no shipped, CL-Z13) + instância real do operador (CL-Z12); volume populacional `[NV]` declarado não-portante para a fatia imposta pelo SWE |
| Evidence strength | adequate | Mecanismos e restrições com primárias `[EV]` datadas (docs rclone/Tauri/systemd, prior art shipped D1–D6, código lido com âncoras); lacunas restantes viram condições de spike, não base do veredito |
| Value vs. inaction | adequate | Inação mantém ≥4 tarefas de terminal com modos de falha documentados a cada first-run; benefício da fatia é por-usuário e determinístico (zero toques no núcleo), sem alegação de volume |
| Feasibility / appetite | adequate | Option A cabe no appetite large aceito pela imposição; cada perna tem prova de mecanismo (sidecar/download pinado, socket-activation, wizard RC assíncrono) e spike-gate antes de virar comportamento |
| Strategic fit | adequate | Decisão de produto do SWE/operador (porteiro nomeado) alinhada às specs 005/006/009 e ao design system vigente; itens que colidiriam com constituição VII/ADR 0007 estão REJECT/DEFER, não contornados |
| Risk posture | adequate | Premortem F1–F6 nomeados com mitigações por desenho (pin+checksum, no-clobber, segredo fora da UI/env, handler separado auditável); residual concentrado no spike de ownership, que é condição do go — não `strong` enquanto o spike não rodar |

Sem soma/média/peso — precedência da trava, abaixo.

## Trava do go (item a item, escopo da Option A)

1. Problem validity ≥ `adequate`? **Sim** (`adequate`).
2. Evidence strength ≥ `adequate`? **Sim** (`adequate`).
3. Conceito recomendado presente com `Recommended option ≠ none`? **Sim** — Option A (concept.md).

Trava satisfeita para a **Option A condicional** abaixo. Não é um `go` integral para o zero-terminal literal em todas as pernas: elevação, binário embutido e autofill de parâmetros estão DEFER/REJECT na matriz.

## Verdict & Rationale

O veredito é **go estreito e condicional** para a Option A (núcleo zero-terminal gerido pela GUI), imposto pelo operador/SWE e sustentado pela evidência disponível:

- O problema é mecânico e determinístico: o shipped exige ≥4 tarefas de terminal por first-run (CL-Z13 `[EV]`), e o operador — usuário real que instalou no Fedora KDE 44 — é o consumidor nomeado que impôs o objetivo. Volume populacional segue `[NV]` e é declarado **não-portante** para esta fatia (mesma lógica do `go` estreito de `platform-installers`: benefício determinístico por usuário, não volume projetado).
- Cada mecanismo necessário tem prova de existência em primária ou produto shipped: wizard OAuth assíncrono do RC com browser local sem colar segredo (CL-Z08), socket-activation/systemd no `rcd` (CL-Z06), download per-user + spawn em produto real (CL-Z11) — sempre com os desvios reprovados corrigidos por desenho (pin+checksum em vez de canal latest; segredo em arquivo `0600` em vez de env; no-clobber em vez de overwrite).
- O que **não** está provado vira condição executável do go, não delegação ao futuro: ownership do daemon só vira comportamento shipped depois de spike que prove ausência de órfão, coexistência com daemon manual, parada limpa e recusa de segunda instância; se o spike falhar para todos os modelos, a fatia volta a shape em vez de nascer insegura.
- Kill integral não se sustenta: K1 não (fricção `[EV]`), K2 não (nenhum prior art resolve daemon+credencial **deste** app — CL-Z11 `[INF]` limitado), K3 não (há opção no appetite imposto), K4 só vale para as pernas REJECT nomeadas abaixo, K5 não (`[NV]` não é evidência de custo>valor). `needs-clarification` foi descartado por instrução expressa do operador e porque as lacunas restantes são spikes executáveis com critério de passagem, não perguntas sem dono.

## Matriz de disposições (camada ASSESS)

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. Gerar credencial RC `0600` no-clobber, só no Rust | ADAPT | M | M | M | A | Escritor atômico existe em lib; falta no-clobber + raiz única decidida no specify (CL-Z05) |
| 2. Binário por download pinado+verificado per-user (sem elevação) | ADAPT | M | M | M | A | Mecanismo shipped análogo (D4/D5) com pin+checksum próprios em vez de canal latest (CL-Z11) |
| 3. Elevação GUI (pkexec/polkit/loja) p/ instalar rclone de distro | DEFER | M | B | M | M | **Gatilho**: download pinado rejeitado/indisponível em teste real, ou emenda ADR 0007 própria aprovando o padrão de elevação; precedente REJECT vigente até lá (CL-Z02) |
| 4. Binário embutido no pacote (sidecar `externalBin`) | DEFER | B | M | B | M | **Gatilho**: demanda offline/air-gap demonstrada ou orçamento de tamanho aprovado, **e** skew de contrato (fork default vs shape do binário) resolvido por probe/seleção derivada de versão (CL-Z03) |
| 5. Ownership do daemon decidido por spike-gate (systemd --user primeiro candidato) | ADAPT | M | B | M | A | Condicional: só vira shipped com prova executada de órfão/porta/parada/singleton; falhou o spike, volta a shape (CL-Z06) |
| 6. Filho da GUI com segredo via env de processo | REJECT | B | B | B | B | `risco/governança` — segredo legível em `/proc/<pid>/environ` + órfão no crash; padrão existe só em teste ignorado (CL-Z06) |
| 7. Autofill nomes+presença via RC/pré-flight | ADOPT | A | A | M | A | Já shipped ponta a ponta nos dois modos (CL-Z04) |
| 8. Autofill de parâmetros/valores (dump ou parse de `rclone.conf`) | REJECT | B | M | M | B | `risco/governança` — VII como escrita; `/config/get` claro restrito a temp config (CL-Z04); reabrir só via portaria constitucional própria |
| 9. Wizard OAuth assíncrono via RC (browser local 53682, sem colar) | ADAPT | M | M | M | A | Peças existem no rclone (CL-Z08); exige plumbing novo (timeout/opt/opener) como condição (CL-Z09) |
| 10. Colar token como caminho primário de OAuth | AVOID | M | M | B | B | Treina comportamento de phishing; uso residual só como fallback quando 53682 estiver bloqueado, com aviso explícito na tela (CL-Z09) |
| 11. Wizard obrigatório bloqueante até tudo pronto | AVOID | M | M | B | B | Diagnóstico já é a superfície; portão bloqueante contraria precedente interno e não é necessário ao zero-terminal |
| 12. Segredo em `localStorage`/store novo | REJECT | B | A | B | B | `risco/governança` — ADR 0006/0008 não cobrem credencial/estado operacional |

Contagem (auditoria): 12 itens · ADOPT=1 (item 7) · ADAPT=4 (1, 2, 5, 9) · DEFER=2 (3, 4) · AVOID=2 (10, 11) · REJECT=3 (6, 8, 12) · não-ADOPT/ADAPT = 7 — regra ≥8 cumprida com rejeições substantivas.

NCs com destino único cumprido: NC-1 (binário dentro do escopo: respondida pela imposição do operador registrada no intake; restrições por caminho em CL-Z02/CL-Z03/CL-Z11) · NC-2 (ownership: modelos e raios em CL-Z06; escolha final = spike-gate do item 5) · NC-3 (fronteira de autofill respondida com fonte em CL-Z04; aceite de produto coberto pela preferência declarada “auxiliando a preencher”).

## If go — Handoff to `/speckit.specify`

- **Problem**: primeiro uso completo exige ≥4 tarefas de terminal (instalar binário, subir daemon autenticado, gravar credencial, exportar env/reabrir) mesmo com a máquina já configurada.
- **Chosen approach**: Option A do concept.md — núcleo zero-terminal gerido pela GUI: binário pinado per-user verificado (ou já presente), credencial gerada em Rust sem eco e sem sobrescrever existente, daemon sob supervisão própria no modelo que passar no spike de ownership, autofill de nomes/presença, e wizard OAuth assíncrono via RC como tranche seguinte do mesmo escopo.
- **Conditions (condicionalidade do go)**: (1) spike de ownership executado **antes** de qualquer spawn shipped (órfão, porta disputada, parada, singleton — critérios no concept.md); (2) derivação de contrato a partir da versão pinada provada contra daemon real no gate, sem env manual no caminho zero-terminal; (3) nenhum comando mutante novo no handler pré-flight sem diff auditável de separação de modos; (4) download somente de versão pinada com checksum commitado no repo — canal latest é REJECT de desenho; (5) segredo nunca em env de processo, UI, IPC além do canal atual de parâmetros, ou log.
- **In scope**: provisão do binário sem terminal; geração da credencial e raiz única; supervisão do daemon; autofill nomes/presença; wizard OAuth assíncrono e formulários de credencial com pré-condições nomeadas por provedor.
- **Out of scope**: itens 3, 4 (DEFER com gatilhos acima), 6, 8, 12 (REJECT), 10 como caminho primário e 11 (AVOID).
- **Success metrics**: zero toques de terminal no first-run completo do escopo (contagem auditável no roteiro); daemon encerrado ao fechar o app nos testes do spike; credencial preexistente nunca sobrescrita; remote OAuth de exemplo criado sem terminal e sem colar segredo.
- **Carried-forward open questions**: modelo de ownership vencedor do spike; raiz única da credencial vs divergência constitucional `.tokens/`; skew de contrato para além do binário pinado; escopos OAuth por provedor e `client_id` próprio do Google (2026).

Specify só com gatilho do operador + R1 citado neste arquivo — este decide apenas oferece; não executa specify nem implementação.
