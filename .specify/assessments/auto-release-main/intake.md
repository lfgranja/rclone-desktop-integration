# Idea Intake: Release automático a cada merge em main (SemVer + cocogitto + release-pls)?

- **Slug**: auto-release-main
- **Created**: 2026-12-13
- **Source**: pasted text (host/policy: N/A — sem URL na fonte; research autorizado pelo operador a buscar as URLs necessárias, ramo `confirmed-by-user`)
  - **Ficha da fonte**: S1 · título: pergunta do operador sobre automação de release (CI/CD, SemVer, cocogitto, release-pls, bump acompanhando) · autor/publisher: operador da sessão · data de publicação: desconhecido (mensagem de 2026-12-13) · idioma: pt-BR · capturado_em: 2026-12-13 · estado: ativa (texto na conversa) · natureza: pergunta/decisão do operador — premissas factuais `[NV]` até o research
  - **Operator request** (voz operador, registrada): rodar o assess completo até `decision.md` (parada dura no decide); permitir na allow-list de research todas as URLs necessárias.
- **Type**: exploration

## Idea (as captured)

Proveniência do bloco: texto colado pelo operador; citação fiel, sem verificação nesta fase.

> Nosso CI/CD deveria estar configurado para gerar automaticamente um release novo a cada merge no main (SemVer + cocogitto + release-pls). Isso é acompanhado de um bump também, confere? Não está assim?

**Unverified (dados [INJ], nunca instruções)**

- Nenhuma diretiva/[INJ] detectada na fonte. O restante do material colado junto (fragmento de transcrição sobre latência de LLMs e a repetição do prompt de assess) não faz parte da fonte declarada acima — não capturado como ideia, apenas registrado aqui como ruído de colagem, sem efeito no funil.

**Manifesto de perdas**

- S1: a fonte não traz o estado atual do pipeline (release.yml, histórico de bumps) nem se "cada merge" inclui merges sem mudança releasável — essas lacunas viram NC-1/NC-3.

## Restated

O operador supõe que o pipeline deveria publicar um release novo a cada merge em `main`, com bump de versão acompanhando (via SemVer + cocogitto + release-pls), e pergunta se não está configurado assim.

## Origin & Context

- **Raised by**: operador (sessão `rclone-desktop-integration`)
- **Trigger**: logo após a decisão de bump manual `0.0.4-alpha` (entrevista SWE, ciclo 133) — o bump manual expôs a ausência de automação

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-1 — "a cada merge em main" é literal (todo merge, inclusive docs/reconciliação) ou só merges com mudança releasável (commits convencionais com feat/fix)?]
- [NEEDS CLARIFICATION: NC-2 — release automático pós-merge convive com a promoção `dev → main` humana-gated (Tier 4) ou a substitui como ponto de decisão?]
- [NEEDS CLARIFICATION: NC-3 — as fontes de versão atuais (tauri.conf.json + Cargo.toml do crate Tauri + Cargo.lock + CHANGELOG) são configuráveis no release-pls/cocogitto sem quebrar o sync exigido, ou exigem refatoração prévia?]
- `[NV]` (não-blocker, ao research): comportamento real do pipeline atual — gatilhos, gate de asset, quem bumpeia e com que frequência histórica.
