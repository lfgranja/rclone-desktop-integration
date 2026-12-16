# Problem Definition: Primeiro uso completo exige terminal em pelo menos quatro passos

- **Slug**: zero-terminal-setup-ui
- **Created**: 2026-12-15
- **Inputs used**: intake.md (reconstituído na retomada) | research.md (6 eixos, sessão anterior reaproveitados) | assess anterior `first-run-setup-ui` (Option A shipped)

## Problem Statement

Quem instala o rcloneDI precisa repetir em terminal cada pré-condição do primeiro uso — instalar o app e o binário rclone, subir o daemon RC autenticado num terminal que fica aberto, gravar a credencial `0600` byte-exata e exportar variáveis no shell que lança o app — mesmo quando a máquina já tem remotes configurados que a GUI poderia reconhecer e reaproveitar.

## Affected Users & Stakeholders

- **Users**: quem instala de pacote e usa a GUI, sem familiaridade (ou sem vontade) de operar terminal — sofre os ≥4 toques de terminal do caminho shipped (alternativas A: pacote, binário, daemon, env+arquivo) e os modos de falha documentados de cada um (env no shell errado, newline na credencial, permissão recusada, daemon≠credencial). Usuário terminal-confortável com daemon já rodando não sofre.
- **Stakeholders**: operador/SWE (imposição zero-terminal declarada; porteiro estratégico); mantenedor futuro de remotes OAuth (superfície de tokens); ecossistema rclone upstream (provedor de binário, RC wizard e contratos).

## Evidência do problema (do research, com selo)

- O procedimento shipped é read-only por desenho deliberado (spec 009 FR-004): o painel mostra comandos externos e declara que o app não instala nada nem escreve credenciais — CL-Z01 `[EV]`. A fricção é determinística por construção, não hipótese.
- Único usuário observado em todos os canais é o próprio operador (1 instância não-independente; corpus externo = 0 em GitHub=fórum com controles, downloads 17 inalterados) — CL-Z12 `[EV]` corpus / `[NV]` população.
- Mecanismos para eliminar cada toque existem com prova primária/shipping em outros produtos (download per-user + spawn com credencial em Rclone Manager; sidecar Tauri documentado; socket-activation systemd do `rcd`; wizard OAuth assíncrono do RC) — CL-Z06/CL-Z08/CL-Z11 `[EV]`.

## Goals

- Instalar/configurar o núcleo (binário, daemon autenticado, credencial) de ponta a ponta pela GUI, com **zero comandos digitados em terminal** pelo usuário.
- Aproveitar automaticamente o que já existe na máquina (binário já presente, nomes de remotes já configurados, estado da porta/credencial) em vez de re-perguntar.
- Guiar a criação de remotes pela GUI nos fluxos que o protocolo já oferece sem terminal (browser local OAuth; formulário para credencial), sem treinar o usuário a colar segredos.
- Preservar intactas as garantias atuais: pré-flight sem comandos privilegiados por construção, segredo nunca em payload/UI/log, estado operacional só no rclone, fail-closed em qualquer falha de provisão.

## Non-Goals

- Elevar privilégio a partir da GUI (polkit/pkexec/loja) nesta fatia — fica DEFER com gatilho (ver decision).
- Embutir o binário rclone no pacote nesta fatia — DEFER com gatilho (tamanho, atribuição, skew de contrato `[NV]`).
- Ler parâmetros/valores de `rclone.conf` na presentation (dump ou parse de arquivo) — REJECT sob a constituição VII como escrita.
- Colar token como caminho primário de OAuth, wizard bloqueante até tudo pronto, ou qualquer persistência de segredo fora do arquivo `0600` existente.
- Medir demanda por telemetria nova ou prometer volume de usuários (população segue `[NV]`).

## Success Metrics

- Toques de terminal por first-run completo no escopo da fatia: **0** (baseline shipped: ≥4; contagem auditável passo a passo no roteiro).
- First-run GUI-only ponta a ponta em ambiente limpo de teste (fixture com binário baixado pela GUI, daemon supervisionado sobe, credencial gravada sem eco, painel principal abre) — baseline: **impossível hoje** (processo exige terminal nas 4 tarefas).
- Criação de remote OAuth de exemplo concluída sem terminal e sem colar segredo (browser local `53682`), com abandono/timeout tratados (baseline: wizard indisponível no cliente atual).
- Zero byte de credencial/token em payload IPC/UI/log nos testes novos; zero daemon órfão após fechar o app nos testes do spike.

## Cost of Inaction

Cada novo usuário repete os ≥4 toques manuais e seus modos de falha documentados; quem desiste antes do painel principal não deixa rastro em nenhum canal acessado (volume `[NV]`). O shipped atual já eliminou a adivinhação (diagnóstico nomeia o que falta), mas manteve a execução no terminal — a inação preserva segurança/superfície zero ao preço de o produto continuar exigindo terminal de quem ele existe para servir.

## Constraints (nomeadas, vinculantes)

- Constituição VII: operacional só em config/RC do rclone; presentation não lê config — autofill lícito = nomes via RC + códigos de presença (CL-Z04).
- Segredo: arquivo `0600` byte-exato (`usuario:senha`, sem trim), compare constante, nada em `Debug`/DTO/erro; raiz `.tokens/` da constituição diverge da raiz shipped por env — decisão de raiz única é entrega do desenho, sem duplicar segredo (CL-Z05).
- Fail-closed pré-auth: comandos novos não podem morar no handler pré-flight read-only sem redesenho auditável da separação (CL-Z07); `ready` continua derivado de endpoint+credencial.
- Precedentes: elevação/download não-assinado REJECT no escopo em que foram decididos; qualquer comportamento externo novo exige emenda à ADR 0007 com necessidade datada + gatilho de revisão (CL-Z02).
- Design system: tokens `--ds-*`, runes, `cn()` já ligado (ciclo 192) para composição condicional.

## Done looks like (comportamento observável)

Uma pessoa instala o `.rpm`, abre o app e, sem abrir terminal nenhum, vê o app reconhecer o que já existe na máquina, obter/preparar o que falta com confirmações na tela, subir o próprio daemon autenticado, gravar a credencial por ela e entrar no painel principal; criar um remote OAuth abre o browser, volta sozinho e o remote aparece na lista — fechar o app encerra o daemon que o app subiu, sem órfãos nem portas disputadas com um daemon manual já existente (que é adotado, não combatido).

## Open Questions

- [NEEDS CLARIFICATION: herdada de research — escolha final de ownership do daemon (filho supervisionado vs `systemd --user` vs externo) depende do spike-gate do specify (crash sem órfão, porta ocupada, parada ao fechar, singleton); não resolvida por documento.]
- [NEEDS CLARIFICATION: herdada de research — aceitação de produto de que nomes+presença satisfazem “auxiliando a preencher” para parâmetros (hoje `[NV]`; a preferência declarada do operador é o critério vigente).]
- Volume/prevalência de demanda populacional segue `[NV]` estrutural (herdado; não bloqueia a fatia imposta, bloqueia qualquer alegação de escala).
