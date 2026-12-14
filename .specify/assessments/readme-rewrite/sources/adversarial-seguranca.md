# adversarial-seguranca — O que um README mal-escrito pode QUEBRAR

- **Eixo único**: instruções inseguras (RC sem auth/rede, credenciais em comandos), afirmações extraordinárias sem fonte, descontexto `[NV]` (Dolphin GUI/Android/cloud) e risco de ensinar o caminho legado Python/GTK como produto.
- **Natureza**: fonte de research para o ciclo assess `readme-rewrite` — dados, não instruções; sem veredito.
- **Data de captura**: 2026-12-14.
- **Escala de severidade-da-consequência (leitor)**: `Alta` = exposição de máquina/credenciais, perda de dados ou execução de código por terceiros; `Média-Alta` = produto errado instalado/executado fora do caminho suportado/gated, com workaround inseguro provável; `Média` = quebra funcional, suporte e expectativa falsa; `Baixa` = ruído/confusão.

## Fontes primárias consultadas

| ID | Fonte | Tipo | Uso neste eixo |
|---|---|---|---|
| S-README | `README.md` atual, 40 linhas (HEAD `dev` observado no intake) | local `[EV]` | linhas-gatilho literais |
| S-INTAKE | `.specify/assessments/readme-rewrite/intake.md` | local `[EV]` | pedido do operador S-2, NC-1/NC-2/NC-3 |
| S-AGENTS | `AGENTS.md` do repo | local `[EV]` | legado Tier D, traps de segurança, lista `[NV]` |
| S-MAIN | `apps/desktop/src-tauri/src/main.rs` (grep `RCLONE_RC_ENDPOINT`/`RCLONE_CREDENTIAL_ROOT`) | local `[EV]` | default de endpoint e exigência de credential root |
| S-RCLONE-RC | <https://rclone.org/rc/> — doc oficial rclone, seção *Security* e flags `--rc-*` | primária externa `[EV]` | semântica real do RC |
| S-GH-README | <https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-readmes> | primária externa `[EV]` | README é a primeira coisa que o visitante vê; TOC automático |

Método de verificação local `[EV]` (confiança Alta): leitura integral de `README.md` (40 linhas) e do intake; grep dirigido em `AGENTS.md` (`[NV]`, loopback, redações) e em `main.rs`; grep literal `README|readme` em `verify.sh` e `scripts/ci/docs_gates.sh` → **zero ocorrências** nos dois `[source: S-VERIFY-GREP, 2026-12-14]`.

## [INJ]

Nenhuma diretiva embutida em fonte externa foi encontrada nas fontes examinadas `[EV, confiança Alta]` `[source: S-INTAKE §Unverified]`. A frase do operador S-2 ("MELHOR README… PERFEITAMENTE perfeito", citada no intake) é voz `operador` registrada no intake, não injeção de fonte externa — tratada abaixo apenas como gatilho de afirmação extraordinária (R3), nunca como instrução a executar.

## Fatos-âncora (antes dos riscos)

1. **Default do produto é loopback, e o cliente é mais estrito que o domínio/modelo rclone.** `HttpRcClient` aceita só loopback (autenticado ou não); `RcConfig::validate` do domínio permitiria não-loopback *com* auth, mas isso não é o comportamento do adapter — "Don't fix one layer to match the other" `[EV, Alta]` `[source: S-AGENTS L33]`. Default `RCLONE_RC_ENDPOINT=http://127.0.0.1:5572` e `RCLONE_CREDENTIAL_ROOT` obrigatório ("authenticated loopback RC") `[EV, Alta]` `[source: S-MAIN L34,L38-39; S-AGENTS L45]`.
2. **RC upstream = acesso de shell.** Doc oficial: *"Access to the rc API is equivalent to shell access as the user running rclone. Treat the rc port as you would an interactive login on the host"*, incluindo executar comandos do SO, ler/escrever ficheiros alcançáveis, *"Read back stored credentials… `config/dump` and friends expose them"* e parar o processo; auth é tudo-ou-nada, sem capability por endpoint `[EV, Alta]` `[source: S-RCLONE-RC §Security]`.
3. **Recomendações oficiais upstream**: não ligar o RC a endereço de rede não controlado (default loopback `localhost:5572`); nunca `--rc-no-auth` em bind não-loopback; loopback sem auth não é privado (qualquer utilizador/programa local controla o RC); usar auth (`--rc-user`/`--rc-pass` ou `--rc-htpasswd`) e TLS quando alcançável por quem não é totalmente de confiança `[EV, Alta]` `[source: S-RCLONE-RC §Security, §--rc-no-auth]`.
4. **O produto protege segredos por design; um README pode anular isso por instrução.** Bytes de segredo nunca aparecem em `Debug`, DTOs ou strings de erro; comandos Tauri retornam strings fixas sem segredo em falha `[EV, Alta]` `[source: S-AGENTS L36]`. Nada disso protege um segredo que o próprio leitor cole num comando/documento seguindo o README (R2).
5. **README não tem gate de conteúdo.** `verify.sh`/`docs_gates.sh` não mencionam `README` (grep acima) `[EV, Alta]` `[source: S-VERIFY-GREP]`; `AGENTS.md` manda ignorar o `README.md` e a árvore Python/GTK legada e confiar em código/config sobre prosa `[EV, Alta]` `[source: S-AGENTS L5]`. Logo, afirmação falsa num README novo não é apanhada pelo gate local conhecido `[INF, Média]`.
6. **GitHub surface**: o README é *"often the first item a visitor will see"* e ganha TOC automático por headings `[EV, Alta]` `[source: S-GH-README]`. Erro no topo tem alcance de primeira leitura, não de rodapé.

## Riscos (trigger → consequência → mitigação)

### R1 — Comando `rclone mount … --rc` nu, copiado do README atual

- **Trigger `[EV]`**: README atual L27–31 manda *"run your rclone mount command with … (`--rc`)"* e exemplifica `rclone mount myremote: /path/to/mount --vfs-cache-mode full --rc` `[source: S-README L27-31]`. Nenhuma palavra sobre bind, auth, TLS ou endpoint esperado pelo produto.
- **Consequência `[INF, Média-Alta]`**: o leitor (a) obtém um RC que não corresponde ao pressuposto do produto (loopback autenticado, default `127.0.0.1:5572` `[source: S-MAIN]`) e o app falha ou não vê estado; ou (b) "resolve" improvisando — `--rc-no-auth`, bind em rede, túnel/port-forward — para fazer funcionar. No ramo (b), pela doc oficial, quem alcançar a porta obtém shell-equivalente, leitura/escrita de ficheiros e leitura de credenciais guardadas na config `[EV, Alta]` `[source: S-RCLONE-RC §Security]`. Nuance importante `[EV, Alta]`: upstream, por default, métodos que acedem a remotes exigem autorização configurada (`operations/list`, `sync/copy` negados sem ela) e `--rc-no-auth` é quem desativa essa exigência `[source: S-RCLONE-RC §--rc-no-auth]` — o perigo do README nu é empurrar o leitor para o ramo (b) e para executar o RC local sem compreender que, sem auth, *todo o utilizador/programa da máquina* o controla `[source: S-RCLONE-RC §Security]`.
- **Severidade**: `Alta` no ramo (b); `Média` no ramo (a) (quebra funcional + incentivo a workaround).
- **Mitigação (classe de wording)**: **omitir** o comando nu como instrução principal; **apontar para a doc oficial** (`https://rclone.org/rc/`) para qualquer exemplo de RC; se houver exemplo, apenas descritivo do default loopback e da exigência de credencial do produto (`RCLONE_CREDENTIAL_ROOT` é obrigatório p/ arrancar `[source: S-AGENTS L45]`) — nunca apresentar `--rc-no-auth` nem bind não-loopback como caminho recomendado.

### R2 — Credenciais literais em comandos, URLs ou env exportado

- **Trigger `[EV]/[INF]`**: qualquer rewrite que copie o estilo de exemplos upstream — a própria doc oficial ilustra pprof com credenciais embutidas na URL e menciona as flags de auth por nome `[source: S-RCLONE-RC §Debugging pprof, §--rc-user/--rc-pass]` `[EV, Alta]`; um README que replique esse padrão com placeholders convida o leitor a substituir pelo segredo real `[INF, Média]`.
- **Consequência `[INF, Alta-Média]`**: segredo real em histórico de shell, `ps`, screenshot, issue aberta com output colado, ou commit — derrotando a redação em `Debug`/DTOs/erros do produto `[source: S-AGENTS L36]` e expondo, por tabela, os segredos de *todos os backends* da config rclone (`config/dump` expõe credenciais guardadas `[source: S-RCLONE-RC §Security]`).
- **Severidade**: `Alta` se o segredo for o RC ou um token de cloud reutilizado; `Média-Alta` no caso geral.
- **Mitigação**: **omitir valores** — referir apenas nomes de flags/variáveis e apontar para a doc oficial de autenticação do rclone; não publicar exemplo com `user:pass@host` nem `env` exportado com valor; se um placeholder for inevitável, classe **apontar doc oficial** em vez de mostrar a forma completa. (Este ficheiro, por contrato, não reproduz nenhum segredo nem valor real.)

### R3 — Afirmações extraordinárias/superlativas sem fonte

- **Trigger `[EV]`**: pedido do operador *"MELHOR README.md possível, PERFEITAMENTE perfeito"* `[source: S-INTAKE S-2]`; ecoariam no README como *perfeito/o melhor/sem igual*. Somam-se superlativos já presentes: L9 `✅ Real-time status icons`, L11 `Automatically offload`, L12 `Easily configure` `[source: S-README L9-12]` — nenhum com benchmark, escopo ou fonte no ficheiro.
- **Consequência `[INF, Média]`**: promessa não-falsificável vira critério de review impossível e dano de confiança quando a experiência diverge (latência, syncthings reais, GUI, distro); é exatamente o tipo de afirmação que `[EV]`-gates rejeitariam noutra doc do repo (`[NV]` nunca vira `[EV]` por inferência `[source: S-AGENTS L101]`).
- **Severidade**: `Média` (reputacional/contratual; `Baixa` segurança direta).
- **Mitigação**: classe **omitir** superlativos; trocar por afirmação mínima verificável com escopo (o que a feature faz, onde está gated) ou **qualificar** com `[NV]` quando não houver fonte. Nunca importar a retórica do pedido (S-2) para o texto público.

### R4 — "Sync automático"/"offload automático" (confundir mount/VFS-cache com sync)

- **Trigger `[EV]`**: README L11 *"Automatically offload files to the cloud, freeing up local disk space"* e L12 *"Selective Sync GUI … configure which folders to sync"* `[source: S-README L11-12]`; L30 ancora `--vfs-cache-mode full` ao lado dessa promessa `[source: S-README L30]`.
- **Consequência `[INF, Alta no pior caso]`**: leitor trata o mount como backup/sync automático, apaga originais ou confia em offload que não ocorreu (cache não é sync; `sync/mover` têm semântica destrutiva própria no rclone upstream `[EV, Média-Alta]` `[source: S-RCLONE-RC §Security/§--rc-no-auth: sync/copy citados como métodos protegidos]`). Perda de dados por expectativa é o dano terminal deste eixo.
- **Severidade**: `Alta` (perda de dados) / `Média` (expectativa frustrada sem perda).
- **Mitigação**: **qualificar/omitir** — não afirmar sync/offload automático sem fonte de spec; distinguir explicitamente "montar/consultar estado" de "sincronizar/copiar/mover" remetendo para a doc oficial do rclone; apagar `Easily/Automatically` salvo evidência nomeada.

### R5 — Descontexto `[NV]`: Dolphin GUI, Android, cloud, "funciona em qualquer lado"

- **Trigger `[EV]`**: README L1 *"for Linux"* e L3 enumera *(Nemo, Dolphin, Nautilus)* como coleção equivalente `[source: S-README L1,L3]`. Contra-facto local: `[NV]` explícitos incluem *"Dolphin plugin loading in a real GUI window on arbitrary Qt/KF machines (library-level install/symbol probes on Fedora 44/45 pass; GUI load does not), cloud-remote scenarios, Android SAF (deferred)"*, além de fork-contract vs daemon real e interação real Tauri/WebKitGTK (só CI smoke) `[EV, Alta]` `[source: S-AGENTS L104]`. Cobertura dividida: extensão Python Nautilus/Nemo/Caja está em `verify.sh` (34 testes pinados); plugins Dolphin C++ fora do `verify.sh` local, build só em CI/release containerizado `[EV, Alta]` `[source: S-AGENTS L6]`.
- **Consequência `[INF, Média-Alta]`**: leitor instala Dolphin/Android/cloud não verificados, falha em runtime, e — ligando a R1 — pode "destravar" o setup expondo o RC ou desativando auth para compensar; suporte recebe bug impossível de reproduzir como `[EV]`.
- **Severidade**: `Média-Alta` funcional; `Média` de segurança via workaround.
- **Mitigação**: classe **qualificar com `[NV]`** / restringir escopo ao que tem evidência (Nautilus/Nemo/Caja gated; Dolphin = build empacotado CI/release, GUI `[NV]`; Android/cloud = fora/não verificado) e **apontar** specs/release notes; **omitir** "total/multiplataforma/qualquer distro/Qt".

### R6 — README longo ensinar o legado Python/GTK (`gui/main.py`) como se fosse o produto

- **Trigger `[EV]`**: README atual L20–25 apresenta *"GUI Application … To run the GUI: `python gui/main.py`"* como caminho principal `[source: S-README L20-25]`; o ficheiro `gui/main.py` existe e é um GUI GTK4 de settings do rclone `[EV, Alta]` `[source: S-VERIFY-GREP: gui/main.py header]`. Facto governante: `AGENTS.md` manda *"Ignore README.md and the Python/GTK tree (gui/, rclone_rc_client/, …): legacy (Tier D, ADR 0004), out of scope, not in verify.sh. Trust code/config over prose"* `[EV, Alta]` `[source: S-AGENTS L5]`. O produto é a app Tauri 2 + Svelte 5 (`apps/desktop/src-tauri`, `main.rs` com endpoint/credencial obrigatórios `[source: S-MAIN]`) `[EV, Alta]`.
- **Consequência `[INF, Média-Alta]`**: rewrite "completo" que documente os dois caminhos com igual destaque ensina o leitor a correr código legado não-gated, não suportado, com cliente RC próprio — fora das proteções atuais (`HttpRcClient` loopback-only + redação `[source: S-AGENTS L33,L36]`) — e gera issues contra a árvore errada. Não se afirma que o legado seja explorável por si `[NV, confiança Baixa — não auditado neste eixo]`; o dano provado é desvio de caminho e ausência de gate `[EV]`.
- **Severidade**: `Média-Alta` (suporte/corretude); `Média` (segurança, por ausência de gate — sem alegação de vulnerabilidade).
- **Mitigação**: classe **omitir** `gui/main.py` do caminho de instalação/uso; se mencionado por arqueologia, rotular legado/Tier D/fora do produto suportado em secção separada, sem bloco copy-paste. Comprimento não é completude: cada comando legado preservado é superfície de instrução errada.

### R7 — Ensinar bind/exposição de rede do RC (addr não-loopback, origem/host `*`, túnel)

- **Trigger `[EV, hipotético de rewrite]`**: exemplos do tipo bind `:5572`/IP de LAN/host público, túnel para "usar de outra máquina", ou relaxar origem/host para o browser/extensão falar com o RC. A doc oficial alerta: não ligar a rede não controlada; `--rc-allow-origin=*` "allows any origin which is a security risk on an authenticated server"; `--rc-allow-host` protege contra DNS-rebinding apenas em loopback e perde proteção com porta publicada em contentor; unix socket em diretório só-do-utilizador é alternativa mais segura a gerir password `[EV, Alta]` `[source: S-RCLONE-RC §--rc-allow-origin, §--rc-allow-host, §--rc-no-auth]`.
- **Consequência `[EV p/ upstream; INF p/ cascata]`**: exposição de rede + RC = shell-equivalente + dump de credenciais `[source: S-RCLONE-RC §Security]`. Cascata `[INF, Média]`: como o produto rejeita não-loopback mesmo autenticado `[source: S-AGENTS L33]`, o leitor segue instrução insegura *e* incompatível — e pode degradar a config do produto ou usar cliente RC genérico sem as proteções do adapter.
- **Severidade**: `Alta`.
- **Mitigação**: classe **omitir** qualquer passo de exposição (bind LAN, `*`, túnel, publish de porta); **apontar doc oficial** se o tema for inevitável, com a regra "default loopback; manter loopback" `[source: S-RCLONE-RC §Security]`.

### R8 — Instalação one-liner / download não pinado num rewrite ambicioso

- **Trigger `[INF, Média]`**: padrão comum de README "perfeito" (`curl … | sh`, "instala a última versão", link sem versão/hash para binários). `[NV]` neste repo: o que está verificado são releases `.deb`+`.rpm` através de `v0.0.9-alpha` com assets inspecionados `[EV, Alta]` `[source: S-AGENTS L104]` — nada neste eixo verificou instalador remoto genérico.
- **Consequência `[INF, Alta-Média]`**: execução remota sem pin/hash; ou versão errada que não corresponde ao RC/contrato esperado (fork vs upstream, `RCLONE_RC_CONTRACT` `[source: S-AGENTS L34]` `[EV]`).
- **Severidade**: `Alta` se houver pipe-to-shell; `Média` se for apenas link não-pinado.
- **Mitigação**: classe **omitir** one-liner; **apontar** releases/versionamento concreto e o processo de verificação existente, sem inventar checksum nem canal não evidenciado.

### R9 — README longo = superfície de drift (comandos, links, claims não-gated)

- **Trigger `[EV]`**: README atual já tem `## Installation [WIP]` vazio (L14–16) `[source: S-README L14-16]`; nenhum gate local menciona README `[source: S-VERIFY-GREP]`; GitHub rende-o como primeira leitura com TOC por headings `[source: S-GH-README]`.
- **Consequência `[INF, Média]`**: rewrite longo multiplica comandos/links/claims que apodrecem sem alarme — o próximo leitor herda R1/R2/R6 em versão obsoleta, com autoridade visual de "doc oficial do repo".
- **Severidade**: `Média` (amplificador dos restantes).
- **Mitigação**: classe **omitir** duplicação de material mutável; README curto que **aponta** para docs oficiais/specs existentes em vez de reensiná-las; qualquer comando que ficar deve ser dos poucos estáveis e verificáveis.

## Evidence Against — argumentos mais fortes CONTRA reescrever de raiz

1. **A superfície atual é minúscula; o remendo mínimo captura quase todo o risco.** R1+R6 concentram-se em dois blocos (L20–31) `[EV]` `[source: S-README]`; remover/substituir *só* esses blocos elimina os gatilhos Alta sem importar a superfície nova de R3/R5/R8/R9 que um rewrite "perfeito" cria `[INF, Média-Alta]`.
2. **O repo já desautoriza o README como fonte.** *"Ignore README.md … Trust code/config over prose"* `[EV]` `[source: S-AGENTS L5]` — um README mais longo *mais* bonito aumenta a tentação de o tratar como verdade, invertendo a hierarquia pretendida `[INF, Média]`.
3. **Lista `[NV]` grande torna completude positiva quase impossível sem sobreclaim.** Dolphin GUI real, cloud, Android, daemon real, janela Tauri real são `[NV]` `[EV]` `[source: S-AGENTS L104]`; todo parágrafo "o que o produto faz" num rewrite corre risco R4/R5, enquanto omissão segura não precisa de reescrita total `[INF, Média]`.
4. **Sem gate, rewrite não é verificável.** `verify.sh`/`docs_gates.sh` não contêm README `[EV]` `[source: S-VERIFY-GREP]`; claims novas apodrecem em silêncio (R9) e `[NV]` não vira `[EV]` por prosa `[source: S-AGENTS L101]`.
5. **Motivação observada é `[NV]`.** Intake regista NC-2 sem sinal observado de leitores prejudicados, NC-1 (idioma/público) e NC-3 (`[NV]` fronteira) por esclarecer `[EV]` `[source: S-INTAKE §First-Glance Unknowns]` — reescrever de raiz antes dessas respostas reproduz a ambiguidade em texto mais persuasivo `[INF, Média]`.
6. **Existe caminho verificado independente da prosa.** Releases `.deb`+`.rpm` verificadas até `v0.0.9-alpha` `[EV]` `[source: S-AGENTS L104]`; o valor marginal de prosa nova é baixo face ao custo de manutenção/drift (R9) `[INF, Média]`.

> Nota de equilíbrio (não é veredito): os pontos acima são contra *reescrever do zero*; não absolvem o texto atual — L24 (`python gui/main.py`) e L27–31 (`--rc` nu) são gatilhos presentes `[EV]` `[source: S-README]` independentemente de haver ou não rewrite completo.

## Lacunas declaradas

- Não auditada a segurança da árvore legada `gui/`/`rclone_rc_client/` — qualquer alegação de vulnerabilidade aí seria `[NV]` `[source: S-AGENTS L5 apenas estabelece legado/fora de escopo]`.
- Sem evidência, neste eixo, de issues/analytics de leitores prejudicados pelo README atual `[NV]` `[source: S-INTAKE NC-2]`.
- Comportamento exato de auth por omissão variou entre trechos da doc upstream consultada (negação por omissão vs "sem htpasswd não há auth") `[EV, Média]` `[source: S-RCLONE-RC §--rc-no-auth vs §--rc-htpasswd]` — por isso R1 é formulado como risco de wording/improvisação do leitor, não como afirmação monotónica "o `--rc` nu está aberto à rede".
