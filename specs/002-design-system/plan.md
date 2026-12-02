# Implementation Plan: VFS Observatory — design system e app shell

**Branch**: `002-design-system` | **Date**: 2026-12-01 | **Spec**: [spec.md](spec.md)

**Input**: `specs/002-design-system/spec.md`, `clarify.md`, `checklists/requirements.md`, assessments `.specify/assessments/design-system/{decision.md,concept.md,research.md}`, `.specify/memory/constitution.md` v1.3.0, `AGENTS.md:159` e o código visual existente em `apps/desktop/src/`.

**Status do artefato**: plano escrito nesta wave documental. Nenhum teste, build, lint, gate, captura ou operação de git foi executado. Resultados descritos como "verificar" são planejados, não observados; contraste e capturas permanecem `[NV]`.

## Summary

Formalizar o **VFS Observatory** como extensão do design system MDMV ratificado e concluir a camada visual do satélite com contrato verificável. A abordagem é uma cadeia de três camadas CSS — `tokens.css` (valores), `base.css` (documento, foco, movimento reduzido) e `components.css` (vocabulário double-bezel e controles) — consumida por componentes Svelte 5 Runes e por um shell de três regiões (`rail`/`workspace`/`aside`). Os dez estados canônicos já modelados em `states.ts` são a espinha semântica das linhas, chips, espectro, filtros e guia vivo. A rota `/design-system` funciona como SSOT demonstrável e reutiliza os componentes do produto. Não há backend, RC, contrato de status ou dependência nova; a única persistência é a preferência de tema em `localStorage`.

O plano preserva a direção decidida e não inventa alternativas: sem Tailwind, sem novas dependências, sem novos estados, sem reestilização da marca.

## Technical Context

**Language/Version**: TypeScript 5 e Svelte 5 Runes (`$state`, `$derived`, `$props`; sem `export let`/stores legados) no front-end; nenhuma alteração em Rust/Tauri nesta feature.

**Primary Dependencies**: as já existentes em `apps/desktop/package.json` — Svelte 5, SvelteKit 2, Vite 6, Vitest 3, Playwright 1.65.1, TypeScript 5, `@tauri-apps/api` 2.13.0. Nenhum pacote de UI, ícone ou fonte é adicionado.

**Storage**: apenas `localStorage` do webview, chave `vfs-observatory-theme`, valores `dark`/`light`; falha de storage é tolerada e não reverte a sessão. Nenhum arquivo de preferência, segredo, banco ou estado operacional é criado.

**Testing**: Vitest com renderização SSR via `svelte/server` para shell, estados, guia e contratos de token; Playwright para shell, tema, filtros, 320 px, `prefers-reduced-motion` e guia. Acessibilidade é verificada por asserções determinísticas de DOM/estilo (nomes acessíveis, alvos, foco, `aria-pressed`) e por contraste calculado dos tokens; capturas em browser/Tauri são evidência complementar, ainda `[NV]`.

**Target Platform**: front-end web do app Tauri v2 (webview desktop em Linux/macOS/Windows), com robustez responsiva até 320 px. Não há alvo mobile nativo nesta feature.

**Project Type**: aplicação desktop com front-end SvelteKit; feature de apresentação dentro de `apps/desktop/src/`.

**Performance Goals**: nenhum custo de runtime adicional — CSS estático, sem dependências de UI; transições apenas em `transform`/`opacity`/cores; nenhuma consulta ou I/O novo no caminho de renderização. A meta é não introduzir layout shift, overflow horizontal em 320 px nem atraso de interação.

**Constraints**: proibido adicionar dependências, Tailwind, chamadas de backend/RC, novos estados canônicos ou escrita de estado operacional; acessibilidade WCAG 2.2 AA; 44 px de alvo; foco visível; redução de movimento; PT-BR; nomes de token `--ds-*` como contrato.

**Scale/Scope**: 1 feature de UI, 16 FRs, 8 SCs, 3 histórias, 3 camadas CSS, 10 estados canônicos, 1 shell, 1 guia vivo, 20 tarefas (T001–T020). Nenhum gate, issue ou release é executado nesta wave.

## Constitution Check

| Âncora | Verificação planejada | Resultado |
|---|---|---|
| I — Trabalho determinístico primeiro | Tokens e contratos definidos antes da implementação; testes `EXPECT RED` antes de cada história; DAG de tarefas com `Bloqueado por:` verificável | PASS planejado |
| II — PBT | Não há invariante de domínio nova; a feature é de apresentação. Invariantes visuais (totalidade dos 10 estados, faixa de percentual 0–100) são cobertas por testes determinísticos de SSR/componente, não por `proptest` | PASS com escopo N/A documentado |
| III — Lint estrito | `svelte-check --tsconfig ./tsconfig.json` existente; `AGENTS.md:159` registra ausência de ESLint/Prettier, que não é introduzida aqui | PASS com ressalva (sem nova configuração de lint) |
| V — Governança SDD | `decision.md` com `Veredito: go`; `clarify.md` com exatamente 3 decisões resolvidas (R3); ordem spec → clarify → plan → checklist → tasks → analyze → converge | PASS |
| VI — Adaptadores | Não aplicável: a feature não importa rclone, RC, SO, persistência, log ou auth; consome apenas o modelo de estado já existente | N/A |
| VII — Estado operacional no rclone | Nenhum estado de remotes/cache/upload é persistido; apenas preferência de tema em `localStorage`, fora do `StateStore` | PASS |
| VIII — Contrato de status trocável | Nenhum contrato de status é alterado; os componentes recebem `PanelStatus` já convertido | PASS |
| Stack §8 / ADR 0001 — Tailwind v4 | `[EV]` o plugin está deferido (`AGENTS.md:159`) e a implementação atual é CSS puro. A feature formaliza a camada existente e **não** introduz Tailwind nem dependência; a divergência fica registrada como risco R-01, não como decisão nova | RESSALVA ACEITA (pré-existente) |
| Acessibilidade MDMV / WCAG 2.2 AA | Requisitos FR-011..FR-013/FR-016 com verificação determinística e contraste calculado | PASS planejado; evidência visual `[NV]` |

Nenhum princípio MUST é relaxado para obter verde. A única ressalva é uma divergência de stack anterior à feature, registrada em `analyze.md` (F004) e em `Risks`.

## Project Structure

### Documentation (this feature)

```text
specs/002-design-system/
├── spec.md                 # 16 FRs, 8 SCs, 3 histórias, edge cases
├── clarify.md              # CL001 tema local, CL002 a11y determinística, CL003 CSS puro/Tailwind
├── plan.md                 # este arquivo
├── checklists/
│   └── requirements.md     # qualidade dos requisitos
├── tasks.md                # T001–T020, test-first, DAG
├── analyze.md              # ANL001–ANL012, achados aceitos
└── converge.md             # append-only, C001
```

### Source Code (repository root)

```text
apps/desktop/
├── src/
│   ├── App.svelte                                  # shell rail/workspace/aside
│   ├── app.html                                    # lang, color-scheme, tema padrão
│   ├── routes/
│   │   ├── +layout.svelte                          # importa as 3 camadas CSS, aplica tema salvo
│   │   ├── +page.svelte                            # entrada do observatório
│   │   └── design-system/
│   │       └── +page.svelte                        # guia vivo
│   └── lib/
│       ├── styles/
│       │   ├── tokens.css                          # SSOT de valores
│       │   ├── base.css                            # reset, foco, movimento reduzido
│       │   └── components.css                      # vocabulário compartilhado
│       ├── design/
│       │   ├── BrandMark.svelte
│       │   ├── Icon.svelte
│       │   ├── ThemeToggle.svelte
│       │   ├── states.ts                           # 10 estados canônicos
│       │   └── tests/
│       │       ├── shell.spec.ts
│       │       └── guide.spec.ts
│       ├── components/
│       │   ├── StatusBar.svelte
│       │   ├── StatusTile.svelte
│       │   ├── StateSpectrum.svelte
│       │   ├── RemoteManager.svelte
│       │   └── tests/
│       │       └── state_visuals.spec.ts
│       └── styles/tests/
│           └── design_tokens.spec.ts
└── tests/e2e/
    ├── shell.spec.ts
    ├── status_visuals.spec.ts
    ├── design_system.spec.ts
    └── a11y_visual.spec.ts
```

**Structure Decision**: manter a estrutura Aroeira existente (`apps/desktop/src`, `lib/components`, `lib/design`, `lib/styles`, `routes`) e adicionar somente testes e o guia. Nenhum novo pacote, diretório de backend ou dependência.

## Design Architecture

### Camada 1 — tokens (`apps/desktop/src/lib/styles/tokens.css`)

Contrato `--ds-*` com dark em `:root` e light em `[data-theme="light"]`:

- **Cor**: `--ds-color-{void,canvas,panel,elevated,inner,text,text-secondary,text-muted,border,border-strong,border-hairline}`, `--ds-color-{brand,brand-strong,brand-ink,accent,accent-ink,success,warning,danger,info,ai,neutral,focus}`.
- **Estado**: `--ds-state-{local,remote,partial,pending,uploading,error,unavailable,disconnected,restarting,unmanaged}` mapeados para tons semânticos.
- **Tipografia**: `--ds-font-{display,body,mono}`, escala `--ds-text-*`, leading/tracking.
- **Espaço**: escala 4 px `--ds-space-1..16`.
- **Raio**: `--ds-radius-{xs,sm,md,lg,xl,pill}`.
- **Profundidade**: `--ds-shadow-{panel,float,inset,core}`.
- **Movimento**: `--ds-ease-{spring,quick,press,exit}`, `--ds-duration-{press,quick,spring,enter}`.
- **Layout**: `--ds-rail-width`, `--ds-aside-width`, `--ds-content-max`, `--ds-touch-target`, `--ds-focus-ring`.

### Camada 2 — base (`base.css`)

Reset universal, superfícies do documento com gradiente sutil, seleção, scrollbar, `:focus-visible` com `--ds-focus-ring`, tipografia base, `::placeholder`, `[hidden]` e `@media (prefers-reduced-motion: reduce)` com 1 ms para animação/transição.

### Camada 3 — componentes (`components.css`)

`.ds-shell`/`.ds-core` (double-bezel com raio externo + padding e núcleo interno), `.ds-panel`, `.ds-button`/`.ds-button--primary`/`--ghost`/`.ds-button__capsule` (Button-in-Button), `.ds-icon-button`, `.ds-chip`, `.ds-badge`, `.ds-progress`, `.ds-metric`, `.ds-toolbar`, `.ds-empty`, `.ds-divider`, `.ds-kbd`, `.ds-state-dot`, `.ds-skip-link`, `.ds-visually-hidden`, `.ds-mono`, `.ds-scroll`.

### Componentes Svelte

- `App.svelte`: shell de três colunas; rail com marca/navegação/ambiente/tema; workspace com `h1`, telemetria e `StatusBar`; aside com `RemoteManager` e "Como funciona".
- `StatusBar.svelte`: espectro, filtros `all/active/errors/stale`, contagens, lista/estado vazio e ação de atualização.
- `StatusTile.svelte`: linha com ícone, path mono, descrição, badge de estado, percentual válido, marcador stale e progresso/geração.
- `StateSpectrum.svelte`: barra proporcional com `role="img"`, resumo, legenda e estado sem observação.
- `RemoteManager.svelte`: painel com carregamento/erro/vazio/lista, somente leitura.
- `ThemeToggle.svelte`: alterna `data-theme`, persiste e expõe rótulo acessível.
- `routes/design-system/+page.svelte`: guia com swatches, tipografia, estados, demos e princípios.

### Data Model

- **ThemePreference**: `'dark' | 'light'`; origem `localStorage` (`vfs-observatory-theme`); padrão `dark`; falha de leitura/escrita não bloqueia.
- **StateMeta**: `label` canônico, `title` PT-BR, `description`, `tone`, `icon`, `order`; `STATE_ORDER` fixa a ordem dos 10 estados.
- **PanelStatus** (existente, somente leitura): `path`, `state`, `percentage?`, `stale?`, `generation`; nenhum campo novo.
- **Amostra do guia**: referência a token/estado/componente real; não é dado persistido.

### Contracts (interfaces de apresentação)

| Contrato | Regra | Consumidores |
|---|---|---|
| Tokens `--ds-*` | Toda cor/tipografia/espaço/raio/sombra/movimento de `base.css` e `components.css` referencia token; nenhuma cor de estado hardcoded em componente | CSS, guia, testes de token |
| `STATE_META` / `STATE_ORDER` | Cobre os 10 estados; cada um tem título, descrição, tom e ícone; ordem estável | `StatusTile`, `StateSpectrum`, `StatusBar`, guia |
| `Props` Svelte | `StatusBar {store}`, `StatusTile {status}`, `StateSpectrum {statuses}`, `RemoteManager {store}`; sem `export let` | `App.svelte`, testes |
| Tema | `document.documentElement.dataset.theme`; rótulo acessível descreve a próxima ação | shell, guia |

## Test Strategy

1. **Testes primeiro por história**: `T001` fixa o contrato de tokens; `T002/T003` antecedem o shell (US1); `T010/T011` antecedem estados/filtros (US2); `T016/T017` antecedem o guia (US3); `T019` antecede o polimento de acessibilidade/captura (T020). Cada tarefa de teste declara `EXPECT RED` e falha antes da implementação correspondente.
2. **SSR/componente (Vitest)**: renderizar `App.svelte` e as páginas com `svelte/server`; verificar landmarks, `h1`, skip link, 10 estados, percentual, stale, filtros, espectro e guia. Testes determinísticos, sem rede, sem relógio real.
3. **Contrato de tokens**: teste estático lê `tokens.css`/`base.css`/`components.css` e verifica presença dos tokens obrigatórios, tema claro e ausência de hex de estado fora de `tokens.css`. É um teste de contrato, não de implementação visual.
4. **E2E (Playwright)**: shell/tema/teclado, filtros e estados, guia, 320/768/1440 px, `prefers-reduced-motion`, nomes acessíveis, alvos de 44 px e captura de tela por tema/largura. As capturas só viram evidência após execução real; nenhuma é afirmada nesta wave.
5. **Contraste**: calcular contraste dos pares texto/fundo e estado/fundo a partir dos valores de token (script de teste, sem dependência nova); registrar resultados por tema. A medição em webview/Tauri permanece pendência.
6. **Regressão**: a suíte existente (`src/**/*.spec.ts` + `tests/e2e`) permanece verde; `package.json` não muda. Nenhum gate é executado nesta wave documental.

## Security

- **Sem novos segredos ou I/O**: a feature não lê arquivos, não chama RC/backend e não expõe credenciais; o único armazenamento é a chave de tema, sem dado sensível.
- **Storage seguro por falha**: leitura/escrita de `localStorage` é envolvida em `try/catch`; falha mantém o tema padrão e a sessão atual.
- **Sem injeção**: nenhum uso de `{@html}`; paths são texto e atributos `title`; nenhum HTML remoto é renderizado.
- **Privacidade**: nenhum telemetria, cookie, fonte remota ou requisição de rede é adicionado.
- **Constituição VII**: nenhum estado de remote/cache/upload é duplicado; a UI continua somente leitura.

## Performance

- CSS estático, sem runtime de UI adicional; nenhum bundle de ícone/fonte é importado.
- Animar somente `transform`, `opacity` e cores; evitar `width`/`height`/`top`/`left` em transições; `prefers-reduced-motion` zera o movimento.
- Paths longos truncam visualmente sem forçar overflow horizontal; o shell empilha em 820 px e reorganiza a telemetria.
- Nenhuma consulta, `fetch` ou I/O no caminho de renderização; o estado chega pronto do store existente.

## Risks

| ID | Risco | Impacto | Mitigação / monitoramento |
|---|---|---|---|
| R-01 | Divergência Tailwind v4 (stack/ADR 0001) versus CSS puro (`AGENTS.md:159`) | Conformidade de stack questionada em revisão | Registrar como dívida pré-existente; não introduzir dependência; reavaliar em ciclo próprio com ADR |
| R-02 | Evidência visual ausente (sem capturas/contraste medido) | SC-005/SC-002 não comprovados | T019/T020 com Playwright e captura browser/Tauri; contraste calculado dos tokens; manter `[NV]` até execução |
| R-03 | Densidade e legibilidade em 320 px | Conteúdo espremido ou overflow | Teste e2e em 320 px; empilhamento do shell; alvos de 44 px; ajuste de padding/telemetria em T020 |
| R-04 | Fontes Noto ausentes no ambiente | Métricas e hierarquia mudam no fallback DejaVu | Testar com fallback; não baixar fonte remota; documentar no DESIGN.md |
| R-05 | Guia divergir do produto | SSOT falsa | Guia reutiliza componentes/tokens reais; teste de paridade em T016/T018 |
| R-06 | Regressão funcional do painel existente | Perda de comportamento de status | Testes existentes + novos e2e; nenhuma alteração em stores/API/RC |

## R6 — tasks-toissues

A conversão de T001–T020 em issues ocorre após `analyze` e antes de `implement`, conforme a constituição. Esta wave não cria, rotula ou fecha issues e não fabrica IDs externos.

## Complexity Tracking

Nenhuma violação nova de princípio MUST ou ADR exige justificativa. A ressalva de Tailwind é pré-existente e está registrada em R-01/F004; a feature não a amplia. Tabela de complexidade vazia por design.

**Outside scope (confirmado)**: novas dependências, Tailwind, mudanças de backend/RC/contrato de status, novos estados canônicos, redesign da marca MDMV, capturas obrigatórias nesta wave documental, release/deploy.
