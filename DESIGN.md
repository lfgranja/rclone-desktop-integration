---
name: VFS Observatory
description: Instrumento local de leitura do estado de cache e upload do rclone — extensão operacional do design system MDMV.
colors:
  brand: "#0077B6"
  brand-dark: "#38BDF8"
  brand-strong-dark: "#7DD3FC"
  brand-ink-dark: "#04121D"
  accent: "#F77F00"
  accent-light: "#AD5900"
  void-dark: "#050505"
  canvas-dark: "#0B0F17"
  panel-dark: "#111827"
  elevated-dark: "#1E293B"
  inner-dark: "#0F172A"
  text-dark: "#F8FAFC"
  text-secondary-dark: "#94A3B8"
  text-muted-dark: "#7F8EA3"
  border-dark: "#1E293B"
  void-light: "#FFFFFF"
  canvas-light: "#F8FAFC"
  panel-light: "#F1F5F9"
  elevated-light: "#FFFFFF"
  inner-light: "#FFFFFF"
  text-light: "#0F172A"
  text-secondary-light: "#475569"
  text-muted-light: "#52627A"
  border-light: "#E2E8F0"
  success: "#10B981"
  success-light: "#047857"
  warning: "#F59E0B"
  warning-light: "#92400E"
  danger: "#EF4444"
  danger-light: "#B91C1C"
  info: "#38BDF8"
  info-light: "#0369A1"
  ai: "#A855F7"
  ai-light: "#6B21A8"
  neutral: "#94A3B8"
  neutral-light: "#475569"
typography:
  display:
    fontFamily: "Noto Sans, DejaVu Sans, sans-serif"
    fontSize: "3rem"
    fontWeight: 700
    lineHeight: 1.05
    letterSpacing: "-0.03em"
  body:
    fontFamily: "Noto Sans, DejaVu Sans, sans-serif"
    fontSize: "1rem"
    fontWeight: 400
    lineHeight: 1.55
    letterSpacing: "normal"
  mono:
    fontFamily: "Noto Sans Mono, DejaVu Sans Mono, monospace"
    fontSize: "0.8125rem"
    fontWeight: 400
    lineHeight: 1.55
    letterSpacing: "normal"
  micro:
    fontFamily: "Noto Sans, DejaVu Sans, sans-serif"
    fontSize: "0.6875rem"
    fontWeight: 700
    lineHeight: 1.2
    letterSpacing: "0.09em"
rounded:
  xs: "0.375rem"
  sm: "0.625rem"
  md: "0.875rem"
  lg: "1.125rem"
  xl: "1.5rem"
  pill: "999px"
spacing:
  1: "0.25rem"
  2: "0.5rem"
  3: "0.75rem"
  4: "1rem"
  5: "1.25rem"
  6: "1.5rem"
  8: "2rem"
  10: "2.5rem"
  12: "3rem"
  16: "4rem"
components:
  button-primary:
    backgroundColor: "{colors.brand-dark}"
    textColor: "{colors.brand-ink-dark}"
    rounded: "{rounded.pill}"
    padding: "0.55rem 1rem"
    height: "2.75rem"
  button-secondary:
    backgroundColor: "{colors.elevated-dark}"
    textColor: "{colors.text-dark}"
    rounded: "{rounded.pill}"
    padding: "0.55rem 1rem"
    height: "2.75rem"
  panel:
    backgroundColor: "{colors.panel-dark}"
    textColor: "{colors.text-dark}"
    rounded: "{rounded.lg}"
    padding: "1rem 1.25rem"
  chip:
    backgroundColor: "{colors.elevated-dark}"
    textColor: "{colors.text-secondary-dark}"
    rounded: "{rounded.pill}"
    padding: "0.35rem 0.8rem"
    height: "2.75rem"
  badge:
    backgroundColor: "color-mix(in srgb, tone 12%, transparent)"
    textColor: "color-mix(in srgb, tone 70%, text 30%)"
    rounded: "{rounded.pill}"
    padding: "0.15rem 0.55rem"
---

# VFS Observatory — Design System

## Overview

O **VFS Observatory** é o modo **Operate** do design system MDMV aplicado ao satélite rclone: um instrumento de leitura, não um dashboard nem uma identidade paralela. A direção visual herda o *Sovereign Structuralism* ratificado — precisão de máquina, contenção estrutural, cor com função e movimento com massa — e a adapta a uma superfície densa de operação: rail de navegação, workspace de estado e aside de contexto.

**Autoridade e SSOT**

- Design system MDMV ratificado: `~/development/MDMV/DESIGN/DESIGN.md` e módulos 01, 02, 05, 06, 10, 11.
- Tokens normativos desta aplicação: `apps/desktop/src/lib/styles/tokens.css` (dark em `:root`, light em `[data-theme="light"]`).
- Camada base: `apps/desktop/src/lib/styles/base.css`.
- Camada de componentes: `apps/desktop/src/lib/styles/components.css`.
- Guia vivo: `apps/desktop/src/routes/design-system/+page.svelte` (`/design-system`).
- Vocabulário de estados: `apps/desktop/src/lib/design/states.ts`.

**Escopo**: tokens, base, componentes, shell, estados, filtros, remotes, tema e guia. **Fora**: novas dependências, Tailwind, backend/RC, novos estados canônicos. **Evidência**: capturas em `docs/design-system/` e e2e de 320 px existem; contraste medido de muted/badges foi calculado, mas auditoria axe/leitor de tela e janela Tauri real seguem `[NV]`.

## Colors

A cor é sinal antes de ser decoração. O dark é o padrão operacional (OLED), o light é primeira classe e todos os estados têm redundância texto + ícone.

### Marca e acento

| Token | Dark | Light | Uso |
|---|---|---|---|
| `--ds-color-brand` | `#38BDF8` | `#0077B6` | sinal, foco, ação primária, upload |
| `--ds-color-brand-strong` | `#7DD3FC` | `#006AA3` | hover/ênfase de marca |
| `--ds-color-brand-ink` | `#04121D` | `#FFFFFF` | texto sobre marca |
| `--ds-color-accent` | `#F77F00` | `#AD5900` | fila/atenção (pendente) |
| `--ds-color-accent-ink` | `#1A0D00` | `#FFFFFF` | texto sobre acento |

O azul MDMV `#0077B6` é a marca canônica no tema claro; `#38BDF8` é sua tradução luminosa no dark. O laranja MDMV `#F77F00` é acento de atenção no dark e recua para `#AD5900` no light para manter contraste de texto.

### Superfícies

| Token | Dark | Light | Papel |
|---|---|---|---|
| `--ds-color-void` | `#050505` | `#FFFFFF` | fundo geral |
| `--ds-color-canvas` | `#0B0F17` | `#F8FAFC` | viewport |
| `--ds-color-panel` | `#111827` | `#F1F5F9` | painel externo |
| `--ds-color-elevated` | `#1E293B` | `#FFFFFF` | menus/controles |
| `--ds-color-inner` | `#0F172A` | `#FFFFFF` | núcleo double-bezel |

Texto: `--ds-color-text` (`#F8FAFC`/`#0F172A`), `--ds-color-text-secondary` (`#94A3B8`/`#475569`), `--ds-color-text-muted` (`#7F8EA3`/`#52627A`). Bordas: `--ds-color-border` (`#1E293B`/`#E2E8F0`), `--ds-color-border-strong`, `--ds-color-border-hairline`.

### Tons e estados

Tons semânticos: `success #10B981` (`#047857` light), `warning #F59E0B` (`#92400E`), `danger #EF4444` (`#B91C1C`), `info #38BDF8` (`#0369A1`), `ai #A855F7` (`#6B21A8`), `neutral #94A3B8` (`#475569`).

Os dez estados canônicos mapeiam para tons (`--ds-state-*`):

| Estado | Tom | Título PT-BR | Ícone |
|---|---|---|---|
| `LocalAvailable` | local (success) | Disponível localmente | check |
| `Uploading` | uploading (brand) | Enviando | upload |
| `PendingUpload` | pending (accent) | Aguardando upload | clock |
| `Partial` | partial (warning) | Cache parcial | layers |
| `RemoteOnly` | remote (info) | Somente no remoto | cloud |
| `Error` | error (danger) | Erro | alert |
| `Disconnected` | disconnected (danger) | Desconectado | cloud-off |
| `Unavailable` | unavailable (neutral) | Indisponível | info |
| `CacheRestarting` | restarting (ai) | Reiniciando cache | restart |
| `Unmanaged` | unmanaged (muted) | Não gerenciado | unmanaged |

**Regra**: nenhum estado é comunicado só pela cor. `StateMeta` sempre fornece título, descrição, tom e ícone; linhas, chips, espectro e guia exibem o rótulo textual.

## Typography

- **Display/body**: `--ds-font-display` / `--ds-font-body` = `"Noto Sans", "DejaVu Sans", sans-serif`.
- **Mono**: `--ds-font-mono` = `"Noto Sans Mono", "DejaVu Sans Mono", monospace` — paths, gerações, contadores, percentuais e dados tabulares.
- Escala: `--ds-text-display 3rem`, `--ds-text-h1 2.25rem`, `--ds-text-h2 1.5rem`, `--ds-text-h3 1.125rem`, `--ds-text-body 1rem`, `--ds-text-small 0.875rem`, `--ds-text-micro 0.6875rem`, `--ds-text-code 0.8125rem`.
- Leading/tracking: display `1.05`/`-0.03em`; heading `1.2`/`-0.015em`; body `1.55`; micro `0.09em` (uppercase de rótulo).
- Hierarquia por peso e escala, não por caixas. Corpo de leitura entre 65–75 caracteres.
- `[NV]` Noto Sans/Mono podem não estar instaladas no ambiente; o fallback DejaVu preserva a hierarquia, mas altera métricas. Nenhuma fonte remota é baixada.

Uso: `h1` uma vez por tela; `h2` por seção; `h3` em painéis. Paths longos usam `.ds-mono` com truncamento visual e `title`.

## Layout

### Shell de três regiões

`grid-template-columns: var(--ds-rail-width) minmax(0, 1fr) var(--ds-aside-width)` com `max-width: var(--ds-content-max)` e `min-height: 100dvh`.

| Região | Conteúdo | Largura |
|---|---|---|
| `aside.rail` | marca, navegação, ambiente, tema | `--ds-rail-width` (15.5rem) |
| `main.workspace` | `h1`, telemetria, ciclo, `StatusBar` | `1fr` |
| `aside.aside` | `RemoteManager`, "Como funciona" | `--ds-aside-width` (20rem) |

**Breakpoints** (`App.svelte`):

- `≤ 1180px`: aside desce para a segunda coluna; vira grade de dois painéis.
- `≤ 820px`: `display: flex; flex-direction: column`; rail vira faixa superior, navegação horizontal, ambiente oculto; telemetria reorganiza.
- `320px`: alvo de robustez; nenhuma rolagem horizontal da página; alvos de 44 px preservados. `[NV]` ainda não medido.

### Espaço

Escala 4 px: `--ds-space-1` 0.25rem … `--ds-space-16` 4rem. Painéis usam `--ds-space-4`/`-5`; seções do guia `--ds-space-12`; rail `--ds-space-6`.

### Movimento

- Molas: `--ds-ease-spring` `cubic-bezier(0.32, 0.72, 0, 1)` (expansão), `--ds-ease-quick` `cubic-bezier(0.22, 1, 0.36, 1)` (entrada), `--ds-ease-press` `cubic-bezier(0.4, 0, 0.2, 1)` (toque), `--ds-ease-exit` `cubic-bezier(0.4, 0, 1, 1)` (saída).
- Durações: press 110 ms, quick 200 ms, spring 520 ms, enter 640 ms.
- Animar apenas `transform`, `opacity` e cores; a saída é mais rápida que a entrada.
- `@media (prefers-reduced-motion: reduce)` em `base.css` fixa animação/transição em 1 ms e desativa `scroll-behavior` suave.

## Elevation & Depth

A profundidade vem de **double-bezel**, não de sombra pesada:

- `.ds-shell`: invólucro externo com padding 6px, hairline `--ds-color-border-hairline`, raio `calc(var(--ds-radius-xl) + 6px)`, fundo `color-mix` do painel, sombra difusa `--ds-shadow-panel`.
- `.ds-core`: núcleo interno com borda `--ds-color-border`, raio `--ds-radius-xl`, fundo `--ds-color-inner` e inset `--ds-shadow-core`.
- `.ds-panel`: painel simples com `--ds-radius-lg`, borda de 1px e `--ds-shadow-inset`.
- Sombras: `--ds-shadow-panel` (difusa, nunca preta dura), `--ds-shadow-float`, `--ds-shadow-inset`, `--ds-shadow-core`.
- Foco: `--ds-focus-ring` = anel de 2px na cor do void + 4px na cor de foco; nunca remover o foco visível.

## Shapes

- Raios concêntricos: núcleo interno = raio externo − padding. Em `.ds-shell` o padding de 6px mantém a geometria.
- Escala: `xs 0.375rem`, `sm 0.625rem`, `md 0.875rem`, `lg 1.125rem`, `xl 1.5rem`, `pill 999px`.
- Botões e chips são pill; painéis são `lg`; shell é `xl` com padding; superfícies de estado usam `md`.
- Ícones: traço fino, alinhados opticamente, decorativos com `aria-hidden`; botão de ícone sempre com `aria-label`.

## Components

Vocabulário em `components.css`; nenhum componente novo deve inventar cor/raio/sombra fora dos tokens.

| Componente | Classe/arquivo | Regra |
|---|---|---|
| Shell double-bezel | `.ds-shell` + `.ds-core` | invólucro externo + núcleo; depth por hairline/inset |
| Painel | `.ds-panel`, `__header`, `__title`, `__body` | borda 1px, raio `lg`, header com divisor |
| Botão | `.ds-button`, `--primary`, `--ghost` | pill, `min-height: var(--ds-touch-target)` (44 px), press `scale(0.97)` |
| Button-in-Button | `.ds-button__capsule` | ícone trailing em casulo circular |
| Botão de ícone | `.ds-icon-button` | 44 px, nome acessível obrigatório |
| Chip/filtro | `.ds-chip` | pill, `aria-pressed`, contagem mono |
| Badge de estado | `.ds-badge` + `data-tone` | rótulo textual + tom; texto `color-mix(tone 70%, text)` sobre tint 12%; nunca só cor |
| Progresso | `.ds-progress` / `__fill` | `role="progressbar"`, valores 0–100; sem percentual inválido |
| Métrica | `.ds-metric` / `__value` / `__label` | número mono + rótulo micro |
| Estado vazio | `.ds-empty` / `__mark` / `__title` / `__body` | ícone, título, explicação e caminho de volta |
| Toolbar | `.ds-toolbar` | agrupamento de chips/filtros com `role="group"` |
| Skip link | `.ds-skip-link` | visível no primeiro Tab |
| Utilitário a11y | `.ds-visually-hidden` | texto só para leitor de tela |
| Linha de estado | `StatusTile.svelte` | ícone, path mono, descrição, badge, percentual válido, stale textual, geração |
| Espectro | `StateSpectrum.svelte` | barra proporcional, `role="img"`, legenda com contagens |
| Remotes | `RemoteManager.svelte` | loading `status`, erro `alert`, vazio e lista somente leitura |
| Tema | `ThemeToggle.svelte` | alterna `data-theme`, persiste, tolera storage indisponível |
| Guia vivo | `routes/design-system/+page.svelte` | swatches, tipos, 10 estados, demos, princípios; mesmos componentes |

## Do's and Don'ts

**Do's**

- Use tokens `--ds-*` para toda cor, tipografia, espaço, raio, sombra e movimento.
- Mantenha cor + ícone + texto em todos os estados; o rótulo canônico é a verdade.
- Preserve 44 px de alvo, foco visível e `aria-label` em controles de ícone.
- Respeite `prefers-reduced-motion`; anime `transform`/`opacity`, nunca layout.
- Trate o tema claro como primeira classe, com contraste AA e o laranja ajustado.
- Reutilize o guia `/design-system` como demonstração viva, não como réplica estática.
- Trunque paths longos visualmente, mantendo o valor acessível.

**Don'ts**

- Não introduza Tailwind, nova dependência de UI/ícone/fonte ou fonte remota nesta feature.
- Não crie paleta, raio, sombra ou componente paralelo ao vocabulário existente.
- Não use Inter/Roboto/Arial como escolha deliberada; não use emoji como ícone de UI.
- Não use borda cinza genérica ou sombra preta dura; use double-bezel e sombras difusas.
- Não use `ease-in-out`/linear como padrão; não anime `width`, `height`, `top` ou `left`.
- Não remova o anel de foco; não dependa só da cor para estado.
- Não escreva estado operacional no cliente: remotes, cache e uploads pertencem ao rclone.
- Não declare conformidade de contraste ou captura sem medição registrada; `[NV]` permanece `[NV]` até evidência.

## Evidence & Screenshots

Capturas observadas em Chromium headless, 1440×1000 (desktop) e 390×844 (mobile), com o mock determinístico `?mock=1`:

| Superfície | Arquivo | Estado |
|---|---|---|
| Observatório escuro | `docs/design-system/observatory-dark.webp` | PASS `[EV]` |
| Observatório claro | `docs/design-system/observatory-light.webp` | PASS `[EV]` |
| Observatório mobile | `docs/design-system/observatory-mobile.webp` | PASS `[EV]` |
| Guia vivo `/design-system` | `docs/design-system/living-guide.webp` | PASS `[EV]` |

A janela Tauri real, contraste medido e auditoria de leitor de tela permanecem `[NV]`. As capturas usam dados ilustrativos do mock; não representam um daemon rclone real.

**Acessibilidade (WCAG 2.2 AA)**

- Contraste mínimo 4.5:1 para texto normal e 3:1 para texto grande/componentes não textuais.
- HTML semântico primeiro; headings em ordem; landmarks nomeados; skip link.
- Alvos ≥ 44 px; foco visível com `--ds-focus-ring`; teclado alcança todo controle.
- `role="status"` para carregamento; `role="alert"` para erro; `aria-pressed` em filtros.
- `[NV]` Auditoria de leitor de tela e captura visual em 320/768 px ainda pendentes; o e2e de overflow em 320 px passa e as capturas em 1440/390 existem em `docs/design-system/`.
