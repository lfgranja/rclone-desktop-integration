# Problem Definition: Primeiro launch exige procedimento manual de terminal fora do app

- **Slug**: first-run-setup-ui
- **Created**: 2026-12-15
- **Inputs used**: intake.md | research.md (6 eixos em `sources/`) | user input (pergunta Fedora KDE 44 + fonte do intake)

## Problem Statement

Quem instala o pacote do app e não vive no terminal precisa, antes de o app existir para ela, subir manualmente um daemon RC autenticado em loopback com usuário/senha em variáveis de ambiente, gravar um arquivo de credencial `0600` byte-exato (`usuario:senha`, sem newline final) e lançar o app do mesmo shell que exportou essas variáveis — um procedimento com modos de falha documentados em cada etapa, executado invisível para o produto, que hoje não registra nenhum usuário externo travando nele nem quantos tentam e desistem.

## Affected Users & Stakeholders

- **Users**: quem instala de pacote (`.deb`/`.rpm`) e lança por ícone/menu, sem daemon já rodando nem config prévia — sofre saída silenciosa do processo sem janela quando a env falta, recusa por newline/permissão da credencial e divergência daemon×arquivo (modos `[EV]` em research CL-11/F5). Usuário terminal-confortável com `rclone rcd` já rodando **não** sofre (contraexemplo `[EV]`+`[INF]`).
- **Stakeholders**: operador/mantenedor (único autor e único demandante observado `[EV]` D-01/D-10) — decide e sustenta suporte; ecossistema rclone upstream (provedor de backends/auth) — fora de governança; usuários dos provedores de nuvem nomeados — impacto só via remotes.

## Evidência do problema (do research, com selo)

- O procedimento e seus modos de falha existem por construção de código/docs: startup fail-closed pré-UI (`main.rs:38-47`), sem trim de newline, rejeição grupo/outros (`auth.rs:62-64`), env só vale no shell que a exportou — CL-01 `[EV]` high.
- Contagem observada de usuários externos travando nos canais acessados (2026-12-15): **0** independentes + 1 autorrelato do operador (não-independente); volume/prevalência na população `[NV]` **bloqueante**; exposição atual de 17 downloads cumulativos torna o zero fraco nos dois sentidos — CL-08 `[EV]` corpus / `[NV]` população.
- Quem já tem rclone configurado não precisa de first-run: RemoteManager atual já lista/cria remotes via RC depois do daemon de pé (CL-04 `[EV]`) — o problema termina onde o terminal do usuário já terminou.

## Goals

- Quem não tem daemon/credencial prontos consegue **saber exatamente qual pré-condição falta** (binário rclone, daemon autenticado de pé, env exportada no contexto de launch, arquivo `0600` sem newline) sem adivinhação por tentativa-e-erro de processo que morre sem janela.
- O caminho feliz continua sendo o de hoje para quem já opera pelo terminal (nenhuma regressão no fluxo com env exportada).
- A ajuda visível não enfraquece as garantias atuais: RC segue autenticado+loopback, segredo não trafega por UI/log, estado operacional continua só no rclone/RC, e nada é instalado/executado com elevação a partir do app.
- A resposta de demanda deixa de ser `[NV]`: algum canal observável (mesmo mínimo) registra tentativas reais de first-run, ou a ausência delas passa a ser informativa em vez de estrutural.

## Non-Goals

- Não substituir o terminal do rclone nem virar instalador de sistema: provisionar pacotes/binários com elevação está fora (precedente no-sudo, CL-03).
- Não duplicar estado operacional: nada de cópia local de `rclone.conf`, tokens ou credencial fora do contrato atual arquivo `0600` + RC (VII, CL-02).
- Não prometer os dez provedores da fonte como compatíveis: IDrive/Sync.com sem backend hoje (CL-05) e OAuth nunca é RC-only do zero (CL-06).
- Não bloquear o produto: wizard obrigatório como portão permanente está fora (precedente AVOID interno, research item 9).
- Não medir demanda por sinônimo de telemetria invasiva nem inventar volume onde a evidência é `[NV]`.

## Success Metrics

- Taxa de first-run concluído por quem instalou o pacote (baseline: **unknown** — sem funil hoje; downloads ≠ tentativas, CL-08).
- Contagem de relatos de falha no setup manual por canal acessível (baseline corpus 2026-12-15: 0 externos `[EV]`; meta é tornar o número observável, não zerar o que não se vê).
- Tempo-e-intervenção humanos no first-run cronometrado com pessoa (baseline: **unknown** — SC-005 de 56,5s mede container que faz o setup por script, não humanos).
- Zero vazamento/divergência de credencial atribuível ao novo fluxo; nenhum processo daemon órfão criado pelo app (baseline atual: app não spawna nada `[EV]`).

## Cost of Inaction

Cada first-run manual repete os modos documentados (env no shell errado, newline, permissão, divergência) com saída do processo como único feedback; quem desiste antes do launch não aparece em issue nenhum. O custo quantificado é `[NV]` (sem fonte de suporte/abandono, CL-11) — a inação preserva segurança e superfície zero ao preço de o produto continuar invisível para quem não opera pelo terminal, num momento em que a exposição pública tem dias (17 downloads).

## Constraints (nomeadas, vinculantes)

- Constituição VII + regras de segredo (`.specify/memory/constitution.md:48,62-64`): operacional só no rclone/RC/cache; presentation não lê config; segredo `0o600`, compare constante, nunca em `Debug`/log/erro de DTO.
- Startup fail-closed atual (`main.rs:38-47` antes do Builder) e loopback-only do adapter — qualquer diagnóstico pré-launch precisa nascer **fora ou antes** desse caminho sem abrir comandos privilegiados pré-auth (premortem F6).
- Precedentes do assess `overlay-setup-ux`: inline dispensável ADOPT, wizard obrigatório AVOID, detecção ADOPT, download-em-runtime DEFER, sudo REJECT; ADR 0006/0008 limitam persistência nova (sem `localStorage` operacional/credencial).
- Design System vigente no código: tokens `--ds-*`, runes Svelte 5, sem `cn()`/shadcn fiados (ADR 0007 dívida 4).
- Formatos publicados: só `.deb`+`.rpm` (famílias Debian/Fedora), demais = fonte.

## Done looks like (comportamento observável)

Uma pessoa que instala o `.rpm` e clica no ícone sem daemon/environ prontos recebe, em vez de um processo que morre, uma explicação acionável do que falta e o comando exato para o seu caso — ou entra direto no app se as pré-condições já estiverem satisfeitas pelo terminal; em nenhum caso o app pede senha de nuvem, eleva privilégio, escreve credencial por ela ou deixa daemon órfão para trás.

## Open Questions

- [NEEDS CLARIFICATION: NC-1 herdada — volume/prevalência de quem trava ou desiste no setup manual (`[NV]` bloqueante em research; destino permanece research, sem segundo destino aqui).]
- [NEEDS CLARIFICATION: NC-2 metade-demanda herdada — qual família (Fedora/.rpm vs Debian/.deb) os usuários reais de first-run atingem primeiro (`[NV]`; restrições já respondidas em research).]
- `[NV]` herdados de research: ownership do daemon se algum dia houver spawn; viabilidade de dirigir `authorize`/`oauthstatus` via RC; escopos OAuth por provedor; comportamento GUI real de estado pré-flight — não resolvidos neste estágio por desenho.
