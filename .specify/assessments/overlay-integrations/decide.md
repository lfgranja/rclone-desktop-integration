# Decision: Integrações de overlay e estado no gerenciador de arquivos

- **Slug**: overlay-integrations
- **Decided**: 2026-12-06
- **Veredito: go** — escopo restrito ao spike Dolphin + publicador da projeção (gate R1 deste assess; **não** aprova as demais plataformas, o P2 inteiro nem R4/R7)
- **Artifacts reviewed**: intake.md (sim) | research.md (sim) | define.md (sim) | shape.md (sim)
- **Prioridade aplicada**: Dolphin → demais Linux → Windows Explorer → macOS → Android → iOS

## Decisões por proposta (uma por plataforma, na ordem do operador)

| # | Proposta | Veredito | Síntese da justificativa | Próximo passo / gatilho |
|---|---|---|---|---|
| 1 | **Dolphin/KDE** — `KOverlayIconPlugin` (KF6) lendo projeção efêmera com cache+watcher | **ADAPT** | É a prioridade com mecanismo público de produção (`KOverlayIconPlugin`), precedente open-source direto (Nextcloud/Insync) e instalação por usuário plausível **sem admin/conta paga**; mas packaging per-user (`libraryPaths()` do Qt) e coexistência com `dolphin-plugins` são `[NV]` — não é adoção às cegas. `getOverlays` na thread de UI proíbe qualquer consulta síncrona. | Spike com os 8 gates de `define.md`. Se packaging/coexistência falharem de forma medida, registrar e parar (fallback socket só com motivo). |
| 2a | **Nautilus/Nemo/Caja** — shim Python único gerado por namespace + projeção do app | **ADAPT** | Os três expõem `InfoProvider`+`add_emblem`, a API sobreviveu à 4.0 e o Nextcloud prova a portabilidade por `sed`; porém Python no processo do Nautilus já derrubou o Files em produção alheia (fev/2026) e Flatpak fica fora. Arquitetura adotada, implementação adaptada e vigiada. | Após o spike Dolphin reusar o mesmo publicador. Inclui prova de crash/loop e degradação sem `python*-gnome`/`nemo-python`. |
| 2b | **Thunar/PCManFM(-Qt)** — fallback via `metadata::emblems` (gvfs), opt-in | **ADAPT** (fallback, sem paridade) | Não existe API de emblema dinâmico (thunarx sem `InfoProvider` — lacuna Xfce aberta desde 2021; PCManFM sem loader). O único caminho sem fork é a escrita GIO na transição, com preservação dos emblemas do usuário e limpeza total na saída. É degradação elegante, não equivalência. | Só depois do núcleo 2a; exige teste de preservação/limpeza e flag opt-in. Se o custo de poluir metadado for recusado em revisão, este item vira **DEFER** sem bloquear 2a. |
| 3 | **Windows Explorer** (integração como um todo) | **DEFER** | Nenhuma implementação de shell Windows neste escopo. O gargalo não é polling (cache+pipe é provado), é distribuição/manutenção — linhas 3a/3b nomeiam os dois mecanismos. | Reavaliar só com instalador assinado sustentável, orçamento de manutenção de shell Windows e medição da escassez de slots — ou mudança de produto (sync engine), que é outra feature. |
| 3a | Windows — overlay clássico COM (mecanismo) | **AVOID** | DLL COM in-process no `explorer.exe` (thread STA; crash derruba o Explorer), registro em **HKLM** (admin, per-machine) e **15 slots/11 úteis** disputados globalmente; órfãos pós-uninstall e Win11 rebaixando handlers legados. Evitar neste produto, não “implementar com cuidado”. | Só reconsiderar se a linha 3 for reaberta com instalador HKLM assinado e inventário de slots medido. |
| 3b | Windows — Cloud Files API (CFAPI) | **REJECT** | Exige ser dono de um sync root com placeholders/reparse points e responder callbacks de hidratação — um sync engine, incompatível com observador read-only sobre mount alheio. | Sem gatilho neste produto; só com mudança de natureza (passar a possuir a réplica). |
| 4 | **macOS Finder** (integração como um todo) | **DEFER** | Nenhuma implementação macOS neste escopo. As linhas 4a/4b separam a única via retomável do que é estruturalmente incompatível. | Gatilhos da linha 4a. |
| 4a | macOS — FinderSync badge-only (retomada futura) | **ADAPT** | FinderSync é a única via honesta para badgear pasta local existente (desde 10.10, não depreciado, porém com UI de habilitação quebradiça entre versões). Retomada desenhada em `research.md` §6: appex badge-only lendo snapshot em App Group, O(1), sem rede no callback. O custo dominante é o processo separado: appex sandboxada + **US$ 99/ano perpétuo** + QA por versão do macOS. | Só com todos: sponsor ≥2 anos de Developer Program; mantenedor com Mac ARM+Intel para QA contínuo; demanda macOS medida; spike assinado provando carga em Sequoia/Tahoe. |
| 4b | macOS — File Provider / Mac App Store | **REJECT** | File Provider pressupõe possuir a réplica em `~/Library/CloudStorage` e enumerable/materializa/evicta pelo sistema — violaria o contrato read-only/sem duplicar estado (a réplica passaria a ser nossa). Mac App Store exigiria sandbox no app inteiro, incompatível com Tauri/sidecars neste escopo. | Sem gatilho neste produto. |
| 5 | **Android** — `DocumentsProvider` (SAF) read-only | **ADAPT** (implementação sequenciada após o desktop estabilizar) | É a integração real do Android (FR-020/FR-021 já especificados): `queryRoots/ChildDocuments/Document`, `openDocument` streaming, `EXTRA_LOADING`, sem mount/root. O precedente sério (RSAF) embute `librclone` — reimplementar 80+ backends em Rust foi rejeitado; logo é app/provedor próprio consumindo o estado canônico, não extensão do binário desktop. | Abrir como story P4 própria quando: painel/overlay Linux estáveis, emulador/dispositivo AGP/Kotlin e ponte de estado local definidos. Não compete com o spike Dolphin. |
| 6a | **iOS** — `NSFileProviderExtension` como produto/distribuição | **REJECT** | Tecnicamente demonstrado, economicamente inviável como distribuição open-source sem backend: US$ 99/ano, Mac/Xcode, provisioning, App Groups e ~20 MB de orçamento de processo para a extensão. Sem backend/conta, não há o que distribuir nem atualizar. | Só reabre com backend + sponsor + decisão de distribuição (TestFlight/Store) — outra feature, fora deste repo hoje. |
| 6b | iOS — spike exploratório | **DEFER** | Um spike sem caminho de distribuição só produziria prova descartável; fica indefinidamente adiado até a linha 6a ter pré-condições. | Reavaliar junto da 6a. |

## Decisões transversais (valem para todas as linhas acima)

| Tema | Veredito | Motivo em uma linha |
|---|---|---|
| Painel como superfície canônica; sem mecanismo ⇒ aviso FR-007 e nada instalado | **ADOPT** (já implementado) | Precedentes Syncthing/rclone validam; é a degradação honesta, não um fracasso |
| Projeção efêmera escrita pelo app (snapshot `0600` com TTL/geração, fora do mount, sem segredo) | **ADAPT** | Único transporte comum que mantém a extensão O(1), burra e sem RC; exige ADR-0005 antes do código |
| Extensão → RC direto / credencial no shell | **REJECT** | Viola fonte única (FR-001), segredo (FR-012) e multiplica parse/auth por processo de shell |
| Consulta *spawn*/helper/síncrona por arquivo pintado | **REJECT** | Anti-padrão documentado (Insync); a thread de UI do gerenciador não tolera |
| Socket persistente servido pelo app | **ADAPT como fallback** | Padrão Nextcloud provado; só entra se a medição do spike condenar arquivo+watcher |
| Daemon/login-item permanente “só para badge” | **DEFER** | Muda o produto (residência, updates, superfície); o spike assume app em execução, declarado |
| CFAPI / File Provider / WinFsp-FUSE próprio / placeholders | **REJECT** | Pressupõem possuir a réplica e transferir arquivos — o oposto do observatório read-only |
| Estado no nome do arquivo (`.cloud`) / `touch` para repintar | **REJECT** | Quebra ordenação/busca e viola read-only |
| Extensões C nativas por gerenciador (3 ABIs) | **DEFER** | Só se o shim Python demonstrar custo real; ganho atual não paga 3× manutenção |

## Scorecard

| Criterion | Rating | Justification |
|---|---|---|
| Problem validity | strong | O painel converge, mas a story P2 (mesmo estado no gerenciador) segue arquitetural com zero adaptadores `[EV]`; a dor é real e localizável por plataforma. |
| Evidence strength | adequate | Contratos e custos de distribuição estão em documentação primária/código de precedentes `[EXT]`; instalação Dolphin, crash do Nautilus, daemon fork real e mounts reais seguem `[NV]` e são tratados como gates, não como fatos. |
| Value vs. inaction | adequate | Fazer nada mantém FR-007 honesto (baseline **ADOPT** acima); o valor incremental é ergonômico (decidir sem sair do gerenciador), não corretivo. Por isso o investimento começa pelo menor custo (Dolphin) e para onde o custo explode. |
| Feasibility / appetite | adequate | Domínio já decide (`OverlayDecisionService`); falta projeção+adaptadores finos. Dolphin é factível como spike; Windows/macOS/iOS são factíveis tecnicamente e inviáveis economicamente hoje. |
| Strategic fit | strong | Preserva fonte única, read-only, sem backend, sem segredo no shell e sem estado local persistido (constituição VI/VII); nenhuma decisão exige virar sync engine. |
| Risk posture | adequate | Riscos nomeados por plataforma (packaging Qt, crash no processo anfitrião, HKLM/11 slots, US$ 99/ano, churn de API) com gates de parada; nenhum risco é transferido silenciosamente para o usuário. |

## Verdict & Rationale

**Veredito: go — apenas para (a) ADR-0005 da projeção efêmera, (b) publicador/testes da projeção e (c) spike Dolphin com os 8 gates de `define.md`.** As demais linhas são decisões registradas, não autorizações de implementação: 2a/2b aguardam o spike; Windows e macOS estão **DEFER** com gatilhos; Android está **ADAPT** sequenciado; iOS está **REJECT** como produto.

O critério que ordenou tudo foi **custo de pintura constante + custo de distribuição por usuário**, não existência de API: toda plataforma tem *alguma* API; poucas sustentam “O(1), por usuário, sem conta paga, sem admin, sem transferir arquivo”. Onde essas condições falham, a resposta honesta é adiar/recusar com o motivo escrito — o painel continua sendo a verdade e o FR-007 continua sendo o comportamento correto.

Este veredito **não** marca T020–T026/T033–T036, não aprova R4/R7, não anexa bundle a release e não autoriza Windows/macOS/iOS. Evidência de spike, quando existir, entra por `[EV]` datado nos artefatos próprios; até lá, packaging Dolphin, coexistência, latência de overlay e frescor permanecem `[NV]`.

## If needs-clarification

Não aplicável ao recorte aprovado (spike). As dúvidas que **não** bloqueiam o spike ficam registradas como condições de retomada:

- `[NV]` Dolphin por usuário sem root em ≥2 distros + coexistência com `dolphin-plugins` (gate 1–2 do spike; se falhar, a linha 1 volta a *decide*).
- `[NV]` Crash/custo do shim Python no Nautilus atual e política Flatpak (condição da linha 2a).
- `[NV]` Sponsor/Mac de QA para macOS e instalador sustentável para Windows (condições das linhas 3–4).
- `[NV]` Emulador/dispositivo Android + viabilidade `librclone`/ponte (condição da linha 5).
- `[NV]` Backend/modelo de distribuição iOS (condição para reabrir a linha 6).
