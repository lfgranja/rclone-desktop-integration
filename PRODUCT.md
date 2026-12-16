# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

- **Operadores de rclone em desktop** que mantêm mounts VFS ativos e precisam saber, sem abrir a CLI ou interpretar respostas RC, se um arquivo está local, apenas remoto, parcial, pendente de upload, em upload, em erro ou indisponível. `[EV]` o produto e os estados canônicos existem para esse fluxo; `[INF]` a frequência e o volume de uso não foram medidos.
- **Pessoas com necessidades de acessibilidade** (baixa visão, daltonismo, sensibilidade a movimento) que precisam de contraste AA, redundância de sinal, alvos de 44 px e respeito a `prefers-reduced-motion`. `[EV]` requisito do design system MDMV; `[NV]` conformidade medida.
- **Mantenedores e revisores de design/engenharia** que precisam de uma fonte de verdade visual e de componentes previsíveis para revisar e evoluir o satélite. `[INF]`

Nenhum perfil de cliente, segmento comercial ou número de usuários é inventado.

## Product Purpose

O VFS Observatory é um **instrumento local de leitura** do estado de cache e upload do rclone. Ele traduz o estado canônico do VFS em uma superfície operacional legível — arquivos, sinais, distribuição e remotes — sem duplicar o estado operacional e sem exigir que o operador interprete o RC bruto.

**Sucesso** significa: o operador reconhece o estado de um arquivo em uma leitura (texto + ícone + cor), navega e filtra sem ambiguidade, e a interface permanece consistente e acessível nos temas escuro e claro. `[INF]` Não há métrica de tempo de tarefa ou taxa de erro medida neste repositório.

## Positioning

**Local-first, read-only observatory over the rclone VFS.** O produto não é um gerenciador de arquivos, um dashboard genérico nem um cliente de nuvem: remotes, cache e uploads continuam pertencendo ao rclone; a interface apenas torna o estado legível e nunca escreve estado operacional. `[EV]` constituição VII e arquivos de implementação.

Um produto vizinho não poderia copiar isso sem abrir mão da fonte de verdade no rclone ou sem duplicar o estado.

## Operating Context

- `[EV]` Aplicação Tauri v2 com front-end web (Svelte 5), executada em desktop; o painel consulta o RC em loopback por meio de uma camada já existente.
- `[EV]` Existe modo mock determinístico (`?mock=1`) para testes e demonstração; produção não cai silenciosamente no mock.
- `[EV]` A UI é em português do Brasil, com paths e dados em Noto Sans Mono.
- `[EV]` O tema escuro é o padrão operacional; o claro é uma escolha persistida no dispositivo.
- `[EV]` O guia vivo fica em `/design-system` e demonstra o vocabulário do produto.
- `[INF]` O uso típico é uma sessão de operação/monitoramento, não leitura editorial longa.

## Capabilities and Constraints

**Capacidades confirmadas**

- `[EV]` Dez estados canônicos: `LocalAvailable`, `Uploading`, `PendingUpload`, `Partial`, `RemoteOnly`, `Error`, `Disconnected`, `Unavailable`, `CacheRestarting`, `Unmanaged`.
- `[EV]` Linhas com path, descrição, badge, percentual de upload válido (0–100), marcador stale e geração.
- `[EV]` Espectro de distribuição, filtros por todos/em voo/erros/obsoletos e painel de remotes somente leitura.
- `[EV]` Tema claro/escuro, skip link, foco visível e tokens de 44 px.
- `[EV]` Guia `/design-system` com cores, tipografia, estados, componentes e princípios.

**Restrições confirmadas**

- `[EV]` Sem novas dependências, sem Tailwind, sem mudanças de backend/RC/contrato de status nesta feature.
- `[EV]` Nenhuma persistência de estado operacional; apenas a preferência de tema em `localStorage`.
- `[EV]` Contraste de tokens medido nos dois temas, axe sem violações e reflow em 320 px no painel, remotes e guia `/design-system` cobertos por testes e2e (2026-12-16; `.specify/validations/a11y-audit/`); capturas em 1440/390 já existem.
- `[EV]` Sessão real com Orca 50.3 julgada compreensível pelo SWE (2026-12-16; uma rota, navegação por Tab).
- `[NV]` As fontes Noto podem não estar instaladas; o fallback do sistema altera métricas.
- `[INF]` Não há autenticação de usuário nesta superfície; o acesso ao RC é responsabilidade da camada existente.

## Brand Commitments

- `[EV]` **MDMV DESIGN v1.0.0 ratificado** (2026-10-08): arquétipo *Sovereign Structuralism*, modo Operate, double-bezel, motion com molas e acessibilidade WCAG 2.2 AA.
- `[EV]` Azul MDMV `#0077B6`; azul-claro `#38BDF8` no escuro; laranja MDMV `#F77F00` como acento; Noto Sans para corpo/display; Noto Sans Mono para paths/dados.
- `[EV]` Nome do produto: **VFS Observatory**; assinatura "MDMV · local-first".
- `[EV]` Direção desta feature: VFS Observatory como extensão do MDMV, não uma identidade paralela.

## Evidence on Hand

- `[EV]` Código visual em `apps/desktop/src/lib/styles/{tokens,base,components}.css`, `lib/design/`, `lib/components/`, `App.svelte`, `routes/design-system/+page.svelte`.
- `[EV]` Design system MDMV em `~/development/MDMV/DESIGN/` (01, 02, 05, 06, 10, 11).
- `[EV]` Spec, plano, tarefas, análise e decisão em `specs/002-design-system/` e `.specify/assessments/design-system/`.
- `[EV]` **Capturas reais** em `docs/design-system/`: `observatory-dark.webp`, `observatory-light.webp`, `observatory-mobile.webp` e `living-guide.webp`, geradas em Chromium headless com o mock determinístico; a janela Tauri real permanece `[NV]`.
- `[EV]` **Ausência declarada**: não há relatório de contraste medido, teste de usabilidade, depoimento de cliente, benchmark ou métrica de adoção neste repositório. Trabalho futuro não deve fabricá-los.

## Product Principles

1. **Instrumento, não dashboard.** Cada elemento responde a uma decisão de operação; densidade não substitui legibilidade.
2. **Sinal com redundância.** Cor, ícone e texto dizem a mesma coisa; nenhum estado depende só da cor.
3. **Local-first.** O estado pertence ao rclone; a interface lê, apresenta e não duplica.
4. **Contenção estrutural.** Profundidade por hairline e inset (double-bezel), não por sombra pesada.
5. **Acessibilidade é requisito.** Contraste, foco, alvos e movimento reduzido não são polimento opcional.

## Accessibility & Inclusion

- `[EV]` Meta: **WCAG 2.2 AA**, alvos mínimos de 44 px, foco visível, HTML semântico, headings em ordem, landmarks nomeados, skip link, nomes acessíveis em botões de ícone e ícones decorativos ocultos.
- `[EV]` `prefers-reduced-motion` reduz animações/transições a 1 ms.
- `[EV]` Contraste medido (2 temas), axe e 320 px no painel, remotes e guia cobertos por testes e2e desde 2026-12-16.
- `[EV]` Sessão real com leitor de tela (Orca 50.3, 2026-12-16) julgada compreensível pelo SWE; a exploração manual completa em outras rotas segue pendente.
- `[NV]` Temas não-Adwaita e list view: a conformidade é requisito e pendência de verificação, não um resultado declarado.
