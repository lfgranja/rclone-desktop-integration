# Concept: Formalizar o bump manual por promoção, sem automação de release por merge

- **Slug**: auto-release-main
- **Created**: 2026-12-13
- **Recommended option**: A — Manter pipeline atual e registrar a política de bump (promoção com mudança releasável ⇒ bump + CHANGELOG no mesmo PR)

## Options

### Option A — Formalizar o manual: política de bump por promoção (menor viável)

- **Sketch**: o comportamento observável não muda de canal — continua havendo bump humano por PR e publicação automática após o merge humano em `main` — mas ganha regra escrita: promoção que entrega mudança releasável (`feat`/`fix`/breaking desde a última tag) carrega bump + entrada de CHANGELOG no mesmo PR; promoção sem mudança releasável não bumpeia e o no-op do `release.yml` é o resultado correto. Nenhuma ferramenta nova entra.
- **Appetite**: small
- **Trade-offs**: responde à pergunta (“não está assim porque não é para estar assim em todo merge”) com evidência e custo de documento; preserva R7 (registro antes do merge) e o Tier-4 (promoção humana continua o portão). Sacrifica a automação do ato de bumpar — que a evidência mostra custar 3 linhas quando necessário.
- **Rabbit holes**: transformar a política em burocracia por merge (a regra é por promoção, não por merge em `dev`); discutir qual tipo de commit conta como releasável além de `feat`/`fix`.
- **O que a derruba**: cadência de releases subir a ponto de o bump manual virar gargalo observável, ou drift de versão se repetir — aí o gatilho registrado reabre a adoção de ferramenta com spike.

### Option B — Adotar release-please como bumper (Release PR)

- **Sketch**: um bot mantém um Release PR aberto em `main`; ao mergeá-lo, versão (Cargo + `tauri.conf.json` via `extra-files`), CHANGELOG e tag são produzidos e a GitHub Release nasce — o `.deb` continua sendo construído pelo `release.yml` em passo seguinte. O operador só precisa mergear o Release PR quando uma release for devida.
- **Appetite**: large
- **Trade-offs**: automação real de bump/changelog/tag e filtro de releasáveis já embutido; em troca, cria um **segundo caminho de merge em `main`** fora da promoção `dev → main`, exige PAT/App para o build subsequente disparar, `prerelease`/`alpha` explícito, permissões novas (`issues`/`pull-requests: write`), e convive mal com o histórico de merge-commits (squash é o recomendado; override não funciona em plain merge). O comportamento no workspace Tauri em subdiretório com dois lockfiles é `[NV]` — exige spike antes de qualquer config canônica.
- **Rabbit holes**: reconciliar o Release PR com a topologia Tier-4 (quem mergeia `main` por fora da promoção?); R7 exige registro por escopo aprovado **antes** — changelog gerado de commits não liga FR/T/bug nem carrega rollback; slider de config (`prerelease`, pre-major, manifest) para reproduzir a convenção `-alpha` atual.
- **O que a derruba**: já está derrubada como troca imediata — o spike de layout + a reconciliação R7/Tier-4 custam mais que todos os bumps manuais observados somados.

### Option C — Cocogitto como bumper (commit+tag locais)

- **Sketch**: `cog check` fiscaliza Conventional Commits no CI e `cog bump --auto`, rodado no ato da promoção, calcula a versão dos commits desde a última tag, sobe os 3 arquivos via hooks, gera changelog e cria commit+tag, que são empurrados de volta.
- **Appetite**: medium
- **Trade-offs**: sem segundo caminho de merge em `main` e com regra explícita de `0.y.z` (nunca auto-1.0.0); em troca, mutação de `tauri.conf.json` é hook caseiro (não há updater nativo), falha de pós-hook não tem rollback (“estado indefinido” na doc), credenciais de escrita no CI para push-back, e o histórico de merge-commits exige `ignore_merge_commits`/escopo por tag para o `check` não reprovar o passado.
- **Rabbit holes**: desenhar os hooks (JSON + Cargo + lock + stage) e provar idempotência; política de push-back sob proteção de branch.
- **O que a derruba**: o custo de config+credenciais+risco de estado indefinido contra um bump manual de 3 linhas — e o `check` sozinho (sem bump) é um item separado e deferível.

### Option D — Não registrar nada (status quo silencioso)

- **Sketch**: o pipeline continua como está e a pergunta “deveria ser automático?” segue sem resposta ancorada; cada promoção decide o bump por memória.
- **Appetite**: small
- **Trade-offs**: custo zero agora; perpetua a premissa falsa, o CHANGELOG inconsistente (2/4 bumps) e o risco de payload pronto sem release por esquecimento.
- **Rabbit holes**: nenhum — é a ausência de decisão.
- **O que a derruba**: a evidência de que os dois únicos custos reais observados (CHANGELOG faltante, payload adiado) são exatamente os que uma linha de política resolve.

## Recommendation

**Option A.** A pergunta pressupunha automação ausente por omissão; a evidência mostra desenho deliberado (asset-gate do ciclo 092, promoção humana como portão exigido pelo HQ) mais ausência de **política escrita de quando bumpar**. As ferramentas candidatas não fazem o que a premissa supõe (nenhuma libera a cada merge), não constroem o asset, e introduzem portão/custo novos desproporcionais ao custo manual medido (3 linhas, zero drift de versão em 11 commits). O conserto barato e correto é escrever a regra e torná-la verificável: bump + CHANGELOG na promoção que entrega mudança releasável.

## Fora do shape:

- Qualquer automação de bump/tag (release-please, cocogitto, semantic-release) — admissível só como spike futuro disparado pelos gatilhos registrados.
- Release a cada merge literal, incluindo docs/reconciliações.
- Mudança no asset-gate, na ordem build-before-create ou no gatilho push-em-`main`.
- Emissão formal de R4/R7 por escopo (decisão SWE separada; este shape não a substitui).

## Assumptions to Validate

- “Mudança releasável” = `feat`/`fix`/breaking desde a última tag (filtro que as próprias ferramentas usam); a specify da política deve fixar a lista e onde ela vive (`release-policy.md`).
- O bump continua pré-merge (no head que o humano aprova) — premissa a validar contra o texto R7 na specify, não a relaxar por conveniência.
- O custo manual permanece o medido (3 arquivos + entrada de CHANGELOG); se a cadência de releases subir materialmente, o item deferido de automação reabre com spike (`--dry-run`) antes de config canônica.
- A convenção `-alpha` incremental (`0.0.x-alpha`) segue a política local; o aperto SemVer é por precedência (item 9), não por componente fixo em `0.y.z`.
