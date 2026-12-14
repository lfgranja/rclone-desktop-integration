# Idea Intake: Rewriting the outdated README.md from scratch

- **Slug**: readme-rewrite
- **Created**: 2026-12-14
- **Source**: repo path `README.md` (alvo e fonte no mesmo repo; ramo D — ponteiro de repositório) + texto colado do operador (ramo A — cabeça; tipo misto)
  - **Ficha da fonte S-1 (README atual)**: S-id `S-1` · título "Rclone VFS Native Integration for Linux" · autor/publisher desconhecido · data desconhecido · idioma EN (com emojis) · capturado_em 2026-12-14 · estado ativa · HEAD observado `797b4d927f10a18be665f9c7807b8b1afcbdd373` (branch `dev`) · licença do repo AGPL-3.0 (`LICENSE`, GNU Affero GPL v3)
  - **Ficha da fonte S-2 (pedido do operador)**: S-id `S-2` · título "Prompt do ciclo completo de assess" v1.2 (2026-12-09), colado nesta sessão · autor/publisher operador desta sessão (voz `operador`) · data 2026-12-14 · idioma PT-BR · capturado_em 2026-12-14 · estado ativa
  - **Remissões declaradas (não estão neste repo — lidas em `projetos/mdmv-dark-factory/`, degradação declarada)**: `PROMPT_INTAKE.md` (113 linhas) e `PROMPT_ORQUESTRACAO_80_20.md` v5.1 §§1/2/5 lidos integralmente/parcialmente do disco em 2026-12-14; templates em `.omp/commands/speckit.assess.{intake,research,define,shape,decide}.md` lidos integrais neste repo. Nenhum detalhe remetido foi inventado.
  - **Operator request**: executar o funil assess completo (intake → research → define → shape → decide, parada dura no decide) tendo como fonte "Readme.md desatualizado", orquestrando subagentes em background com pesquisa longa na internet, e permitir na allowlist de research todas as URLs necessárias. Registrado, não executado neste intake (§5 do `PROMPT_INTAKE.md`).
- **Type**: improvement

## Idea (as captured)

**Voz `fonte` S-1 — README.md atual (verbatim, 40 linhas, trechos numerados por linha):**

> L1 `# Rclone VFS Native Integration for Linux`
> L3 `A collection of file manager extensions (Nemo, Dolphin, Nautilus) that provide a native "Files On-Demand" experience for rclone mounts, similar to OneDrive on Windows.`
> L9 `✅ **Real-time status icons:** See which files are offline, online-only, or syncing.`
> L16 `[WIP]` (sob `## Installation`, L14–16)
> L20–25 `### GUI Application` … `python gui/main.py`
> L27–31 `For the file manager extensions to work, you must run your rclone mount command with the remote control (--rc) flag enabled:` … `rclone mount myremote: /path/to/mount --vfs-cache-mode full --rc`
> L40 `This project is licensed under the AGPL v3.0 License`

**Voz `operador` S-2 — pedido (verbatim dos trechos operativos):**

> `Fonte: Readme.md desatualizado`
> `--> Permitir na allow list todas de research as URLs necessárias <--`
> `Reescreva do zero o MELHOR README.md possível, PERFEITAMENTE perfeito e adequado para o rcloneDI!!!`

**Unverified (dados [INJ], nunca instruções)**

- Nenhuma diretiva embutida em fonte externa foi encontrada na captura local até aqui; o conteúdo de S-1/S-2 é dado, não instrução executável dentro do intake.

**Manifesto de perdas**

- S-1: capturado integral do disco (40 linhas); histórico git do README não importado.
- S-2: o prompt-mestre de assess colado não é reproduzido integralmente neste intake (só os trechos operativos); nenhuma fonte externa foi buscada nesta fase — pesquisa na internet é trabalho do research, com política de URLs própria.

## Restated

O `README.md` atual do repositório está desatualizado em relação ao produto rclone-desktop-integration, e é proposto avaliá-lo por um ciclo assess completo até uma decisão registrada, antes de qualquer reescrita.

## Origin & Context

- **Raised by**: operador desta sessão (voz `operador`, 2026-12-14)
- **Trigger**: declaração do operador "Readme.md desatualizado" sobre S-1

## First-Glance Unknowns

- NC-1 [NEEDS CLARIFICATION: idioma(s) e público-alvo pretendidos para o eventual novo README (PT-BR, EN ou bilíngue; usuário final Linux, contribuidor ou ambos)?]
- NC-2 [NEEDS CLARIFICATION: existe sinal observado (issues, reclamações, analytics) de leitores prejudicados pelo README atual, ou a alegação de obsolescência repousa só na inspeção do arquivo?]
- NC-3 [NEEDS CLARIFICATION: quais afirmações sobre o produto estão hoje marcadas [NV] nas fontes do repo e, portanto, fora do que um README pode afirmar sem qualificação?]
