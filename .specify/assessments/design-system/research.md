# Idea Research: VFS Observatory — design system e app shell

- **Slug**: design-system
- **Created**: 2026-12-01
- **Evidence confidence (overall)**: medium — o design system MDMV ratificado e os arquivos locais de implementação são `[EV]`; contraste medido, capturas e comportamento real em webview/Tauri são `[NV]`.

## Convenção de evidência

- `[EV]` — arquivo, comando ou artefato local lido diretamente nesta wave.
- `[NV]` — requisito ou alegação ainda não verificada ao vivo (captura, medição, execução de teste).
- `[INF]` — inferência do agente, sem fonte primária direta; hipótese, não evidência.

## Fontes primárias

| # | Fonte local | Afirmação observada | Classe |
|---|---|---|---|
| S1 | `~/development/MDMV/DESIGN/DESIGN.md` | Design system MDMV v1.0.0 ratificado: arquétipo *Sovereign Structuralism*, modos Persuade/Read/Operate, anti-patterns banidos (Inter/Roboto/Arial, bordas cinzas genéricas, sombras duras, motion linear), fundações de marca e tokens. | `[EV]` |
| S2 | `~/development/MDMV/DESIGN/02-color-system.md` | Azul MDMV `#0077B6`, laranja `#F77F00`, dark OLED `#050505`–`#0F172A`, light `#FFFFFF`/`#F8FAFC`/`#F1F5F9`; laranja não carrega texto em fundo claro (`#AD5900` para AA); nenhum estado só por cor (WCAG 1.4.1). | `[EV]` |
| S3 | `~/development/MDMV/DESIGN/05-haptic-double-bezel.md` | Double-Bezel: invólucro externo com hairline e núcleo interno com inset; raio interno = raio externo − padding; Button-in-Button para CTA. | `[EV]` |
| S4 | `~/development/MDMV/DESIGN/06-motion-fluid-dynamics.md` | Molas `cubic-bezier(0.32, 0.72, 0, 1)` e `cubic-bezier(0.22, 1, 0.36, 1)`, press 90–120 ms, saída 30–50% mais rápida, apenas `transform`/`opacity`, `prefers-reduced-motion` obrigatório. | `[EV]` |
| S5 | `~/development/MDMV/DESIGN/10-accessibility-compliance.md` | WCAG 2.2 AA/AAA, foco visível com anel e offset, skip link, alvos de toque, HTML semântico, ícones decorativos com `aria-hidden`, botões de ícone com `aria-label`. | `[EV]` |
| S6 | `~/development/MDMV/DESIGN/11-tokens-tailwind-implementation.md` | Tokens DTCG, status `success #10B981`, `warning #F59E0B`, `danger #EF4444`, `info #38BDF8`, `ai #A855F7`; movimento com mola; Svelte 5 Runes. | `[EV]` |
| S7 | `apps/desktop/src/lib/styles/tokens.css` | 162 linhas; tokens `--ds-color-*`, `--ds-text-*`, `--ds-space-*`, `--ds-radius-*`, `--ds-shadow-*`, `--ds-ease-*`, `--ds-duration-*`, `--ds-rail-width`, `--ds-aside-width`, `--ds-touch-target: 2.75rem`; dark em `:root`, light em `[data-theme="light"]`; estados semânticos mapeados. | `[EV]` |
| S8 | `apps/desktop/src/lib/styles/base.css` | Reset, superfícies do documento, seleção, scrollbar, `:focus-visible` com `--ds-focus-ring`, tipografia base e bloco `@media (prefers-reduced-motion: reduce)` com duração de 1 ms. | `[EV]` |
| S9 | `apps/desktop/src/lib/styles/components.css` | Camada de componentes: `.ds-shell`/`.ds-core` (double-bezel), `.ds-panel`, `.ds-button` (pill, `min-height: var(--ds-touch-target)`), `.ds-chip`, `.ds-badge`, `.ds-progress`, `.ds-empty`, `.ds-metric`, `.ds-toolbar`, `.ds-skip-link`, `.ds-visually-hidden`. | `[EV]` |
| S10 | `apps/desktop/src/App.svelte` | Shell `grid` de três colunas (`--ds-rail-width`, `1fr`, `--ds-aside-width`), `max-width: var(--ds-content-max)`; rail com marca, navegação, ambiente e `ThemeToggle`; workspace com `h1`, telemetria e `StatusBar`; aside com `RemoteManager` e painel "Como funciona"; `aria-label` em landmarks; breakpoints 1180 px e 820 px. | `[EV]` |
| S11 | `apps/desktop/src/lib/design/states.ts` | Dez estados canônicos em `STATE_ORDER` (`LocalAvailable`, `Uploading`, `PendingUpload`, `Partial`, `RemoteOnly`, `Error`, `Disconnected`, `Unavailable`, `CacheRestarting`, `Unmanaged`), cada um com título PT-BR, descrição, tom, ícone e ordem. | `[EV]` |
| S12 | `apps/desktop/src/lib/design/ThemeToggle.svelte` | Alterna `data-theme` em `document.documentElement`, persiste em `localStorage` sob `vfs-observatory-theme`, tolera storage indisponível, botão com `aria-label` e `data-testid`. | `[EV]` |
| S13 | `apps/desktop/src/routes/design-system/+page.svelte` | Guia vivo com sete swatches de cor, escala tipográfica, dez estados, três demos de componentes e cinco princípios; usa os mesmos componentes e tokens; link de retorno ao observatório e `ThemeToggle`. | `[EV]` |
| S14 | `apps/desktop/src/lib/components/{StatusBar,StatusTile,StateSpectrum,RemoteManager}.svelte` | Linhas de estado com `data-tone`, badge textual, percentual validado 0–100, `stale` explícito, geração; filtros `all/active/errors/stale` com `aria-pressed`; espectro com `role="img"`, legenda textual e estado vazio; remotes com estados busy/error/empty/list. | `[EV]` |
| S15 | `apps/desktop/src/routes/+layout.svelte`, `src/app.html` | Importa `tokens.css`, `base.css`, `components.css`; aplica tema salvo no `onMount`; `html lang="pt-BR" data-theme="dark"` e `color-scheme: dark light`. | `[EV]` |
| S16 | `apps/desktop/package.json`, `vite.config.ts` | Svelte 5, SvelteKit, Vite 6, Vitest 3, Playwright 1.65.1, TypeScript 5; sem Tailwind, sem dependências de ícone/axios; Vitest descobre `src/**/*.spec.ts`; e2e em `tests/e2e/`. | `[EV]` |
| S17 | `.specify/memory/constitution.md` v1.3.0 | TDD obrigatório; Svelte 5 Runes; Tailwind v4 citado na stack; acessibilidade e evidência `[EV]`/`[NV]`; TDD com `EXPECT RED`. | `[EV]` |
| S18 | `AGENTS.md:159` | "no Tailwind plugin yet (deferred); no ESLint/Prettier configured." | `[EV]` |

## O que já existe e o que falta

- **Tokens**: a paleta, tipografia, espaço, raios, sombras e movimento já estão centralizados em `tokens.css`; o tema claro redefine superfícies, marca e tons semânticos. `[EV]`
- **Componentes**: a linguagem compartilhada já usa double-bezel, alvos de 44 px (`2.75rem`) e foco por `box-shadow`; `components.css` é a camada normativa. `[EV]`
- **Shell**: as três regiões existem e respondem em 1180 px/820 px; a densidade em 320 px não foi testada. `[EV]`/`[NV]`
- **Guia vivo**: a rota `/design-system` renderiza tokens, estados e componentes, mas não possui teste dedicado no worktree. `[EV]`
- **Evidência visual**: não há capturas nem medições de contraste em navegador; não há `PRODUCT.md`/`DESIGN.md`. `[EV]` para ausência, `[NV]` para o resultado visual.
- **Tailwind**: a stack/ADR 0001 pedem Tailwind v4, mas o plugin está deferido e a implementação atual é CSS puro; a feature não introduz dependência. `[EV]`/risco de conformidade.

## Users & Demand

`[EV]` O satélite é operado por quem usa `rclone mount` e precisa ler o estado de cache/upload sem interpretar RC bruto. `[INF]` O ganho esperado é reduzir leitura de payload e ambiguidade visual; não há métrica de adoção, tempo de tarefa ou erro de operador medida neste repositório. Nenhum número de usuários é inventado.

## Constraints & Implications

1. **Sem novas dependências**: ícones e marca são componentes Svelte locais; nenhum pacote de UI, fonte ou ícone é adicionado. Isso força um inventário pequeno e explícito de ícones em `Icon.svelte`.
2. **Sem Tailwind**: a camada CSS puro é a fonte de verdade; a divergência com ADR 0001 fica registrada como risco, não como nova decisão de arquitetura.
3. **Sem backend/RC**: a feature só consome o estado já exposto; nenhum contrato de status muda.
4. **Acessibilidade verificável**: a redundância cor+ícone+texto já está no modelo `STATE_META`; foco, alvos e redução de movimento precisam de testes e captura.
5. **Tema claro é primeira classe**: `[data-theme="light"]` redefine tokens; contraste e legibilidade precisam ser medidos, não presumidos.

## Research Verdict

A direção **VFS Observatory** é uma extensão coerente do design system MDMV ratificado, não uma identidade nova. O maior risco não é conceitual: é a ausência de evidência visual e de testes dedicados ao guia/shell. A especificação deve tratar tokens, estados, acessibilidade e responsividade como requisitos verificáveis, e registrar capturas/contraste como pendência `[NV]` até execução real.
