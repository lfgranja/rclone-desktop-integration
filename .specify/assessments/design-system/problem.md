# Problem Definition: VFS Observatory — design system e app shell

- **Slug**: design-system
- **Created**: 2026-12-01
- **Inputs used**: intake.md (sim) | research.md (sim) | código local (sim)
- **Status**: Draft

## Problem Statement / Declaração do Problema

O satélite rclone já possui uma camada visual em implementação — tokens, CSS de componentes, shell de três regiões, estados e guia `/design-system` — mas ela **não está especificada, testada como sistema nem documentada como fonte de verdade**. O resultado é um risco de deriva: um estado pode perder o par ícone+texto, uma cor pode escapar dos tokens, o tema claro pode ficar abaixo de AA, o guia pode divergir do produto e o shell pode quebrar em larguras estreitas sem que nada acuse. `[EV]` para a existência dos arquivos; `[NV]` para o comportamento visual e a conformidade.

Em uma frase: **falta um contrato verificável para a linguagem visual do VFS Observatory**, não uma nova identidade visual.

## Evidências Observadas

- `[EV]` `apps/desktop/src/lib/styles/{tokens,base,components}.css` já centralizam cor, tipografia, espaço, raio, sombra, movimento, foco e componentes. Não há teste dedicado a esses contratos.
- `[EV]` `apps/desktop/src/lib/design/states.ts` define os dez estados canônicos com título, descrição, tom e ícone; `StatusTile.svelte` depende deles.
- `[EV]` `App.svelte` monta rail/workspace/aside com breakpoints 1180 px e 820 px; `base.css` implementa `prefers-reduced-motion`; `.ds-button` usa `min-height: var(--ds-touch-target)`.
- `[EV]` `apps/desktop/src/routes/design-system/+page.svelte` existe e reutiliza componentes/tokens, mas não há teste Vitest/Playwright dedicado no worktree.
- `[EV]` `PRODUCT.md` e `DESIGN.md` não existem na raiz; `specs/002-design-system/spec.md` é o template.
- `[NV]` Não há capturas de tela, medição de contraste em navegador/webview, teste em 320 px ou evidência de leitor de tela.
- `[NV]` As fontes Noto Sans / Noto Sans Mono podem não estar instaladas; o fallback para DejaVu altera métricas e não foi avaliado visualmente.
- `[INF]` Não há métrica de uso ou de erro de operador; o custo da falta de sistema é inferido do risco de deriva, não medido.

## Affected Users & Stakeholders

- **Operadores de rclone** — precisam distinguir estado local, remoto, parcial, pendente, erro e indisponível em uma leitura, sem depender só de cor (`[EV]` modelo de estados; `[INF]` ganho de leitura).
- **Pessoas com baixa visão, daltonismo ou sensibilidade a movimento** — precisam de contraste AA, redundância de sinal, alvos de 44 px e respeito a `prefers-reduced-motion` (`[EV]` requisito MDMV; `[NV]` conformidade medida).
- **Mantenedores e revisores de design** — precisam de uma SSOT (`DESIGN.md`) e de um guia vivo que não divirja do produto (`[EV]` ausência atual).
- **Desenvolvedores do satélite** — precisam de tokens e componentes previsíveis para não reabrir decisões visuais a cada tela (`[INF]`).

## Scope

**Dentro**: tokens, CSS base/componentes, shell de três regiões, estados/linhas/chips, espectro, filtros, painel de remotes, tema claro/escuro, guia vivo, documentação `PRODUCT.md`/`DESIGN.md`, testes SSR/componentes e e2e.

**Fora**: novas dependências, Tailwind, mudanças de backend/RC/contrato de status, novos estados canônicos, redesign da marca MDMV, capturas visuais obrigatórias nesta wave documental, release/deploy.

## Why Now

A implementação visual existe no worktree e tende a ser revisada como código isolado. Sem spec, testes e SSOT, cada ajuste futuro reabre a interpretação da marca e da acessibilidade. Formalizar agora custa pouco e evita que a deriva se consolide. `[INF]`
