# Idea Intake: VFS Observatory — design system e app shell

- **Slug**: design-system
- **Created**: 2026-12-01
- **Source**: direção do operador (worktree `feature/028-design-system`) + código local
- **Type**: refinement / extension de sistema de design existente

## Idea (as captured)

> "Criar o pacote SDD da feature 002-design-system: design system e refresh do app shell do VFS Observatory, estendendo o design system MDMV ratificado (sovereign structuralism, OLED dark padrão + tema claro, Noto Sans corpo/display, Noto Sans Mono para paths/dados, painéis double-bezel, azul MDMV `#0077B6` / azul-claro `#38BDF8` no escuro, laranja MDMV `#F77F00` como acento, movimento com mola). Escopo: tokens, CSS base/componentes, app shell rail/workspace/aside, espectro de status, linhas/chips de estado, filtros, painel de remotes, alternância de tema e guia vivo em `/design-system`. Sem novas dependências, sem Tailwind, sem mudanças de backend/RC. Acessibilidade WCAG 2.2 AA, alvos de 44 px, foco visível, redundância texto+ícone+cor, movimento reduzido, títulos e papéis semânticos. Testes Vitest SSR/componentes e Playwright e2e; capturas visuais via browser/Tauri depois."

A direção **VFS Observatory** já está materializada em arquivos não commitados do worktree; esta feature a torna explícita, especificada e verificável, sem inventar uma nova identidade visual.

## Restated

Formalizar e concluir a camada visual do satélite rclone: um instrumento de operação que traduz o estado canônico do VFS em uma interface legível, consistente e acessível. O trabalho cobre o vocabulário de tokens (cor, tipografia, espaço, raio, profundidade, movimento), as camadas CSS base/componentes, o shell de três regiões, a visualização dos dez estados canônicos, filtros e painel de remotes, o tema claro/escuro e um guia vivo que renderiza o próprio sistema. O backend, o contrato RC e o modelo canônico de estado permanecem intocados.

## Origin & Context

- **Raised by**: operador do satélite `rclone-desktop-integration`; a direção visual "VFS Observatory" consta da autorização desta wave e não substitui a autoridade do design system MDMV.
- **Trigger**: `[EV]` o worktree contém implementação visual em andamento (`apps/desktop/src/lib/styles/`, `apps/desktop/src/lib/design/`, `apps/desktop/src/routes/design-system/`, alterações em `App.svelte`, `StatusBar.svelte`, `StatusTile.svelte`, `RemoteManager.svelte`), mas `specs/002-design-system/spec.md` ainda é o template SDD vazio. `[EV]` `PRODUCT.md` e `DESIGN.md` não existem na raiz do worktree.
- **Codebase pointer**: `/home/luis/development/MDMV/projetos/rclone-desktop-integration/.specify/queue/worktrees/design-system` (branch `feature/028-design-system`).
- **Authority**: `[EV]` `.specify/memory/constitution.md` v1.3.0; `[EV]` `~/development/MDMV/DESIGN/DESIGN.md` e módulos 01–11 (design system MDMV ratificado em 2026-10-08); `[EV]` `AGENTS.md:159` registra "no Tailwind plugin yet (deferred)".

## First-Glance Unknowns

- `[NV]` Não há capturas visuais (dark/light, desktop/estreito) nem medição de contraste em navegador real; a conformidade WCAG 2.2 AA é requisito, não resultado observado.
- `[NV]` A disponibilidade local das fontes Noto Sans / Noto Sans Mono não foi verificada; o fallback `DejaVu` pode alterar métricas.
- `[NV]` A densidade em 320 px não foi medida; o shell colapsa em 820 px e 1180 px, mas a legibilidade das linhas de estado nessa largura é desconhecida.
- `[EV]` A stack/ADR 0001 citam Tailwind v4, enquanto `AGENTS.md:159` registra o plugin como deferido e a implementação usa CSS puro; a divergência é pré-existente e precisa ser registrada, não silenciada.
- `[INF]` Não foram localizadas métricas de uso, testes de usabilidade ou reclamações de operadores sobre a interface; o valor é inferido do fluxo de operação, não medido.
