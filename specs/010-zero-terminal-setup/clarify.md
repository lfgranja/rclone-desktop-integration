# Clarify: zero-terminal-setup (R3 — máx. 3 esclarecimentos, um por vez)

**Data**: 2026-12-15 · **Origem**: assess `zero-terminal-setup-ui` (go condicional Option A; NC-1/NC-2/NC-3 com destinos no research)

## Q1 — Raiz efetiva da credencial quando a env está ausente (NC-2/NC-3)

- **Pergunta**: o caminho pronto continua exigindo `RCLONE_CREDENTIAL_ROOT` exportada, ou a raiz padrão por usuário passa a valer quando a env falta?
- **Estado da evidência**: `[EV]` — hoje env ausente cai no pré-flight mesmo com arquivo válido na raiz padrão que o próprio painel sugere (`$HOME/.config/rclone-desktop-integration`); exigir export manual é um dos toques de terminal que a spec existe para eliminar.
- **Resolução (default registrado)**: **raiz efetiva = env não-vazia, senão o padrão por usuário** — nos dois modos, pela mesma resolução do diagnóstico e do startup. Env presente continua mandando (compatibilidade total com o shipped). Não se escreve em `.tokens/` (divergência constitucional pré-existente não é alargada nem duplicada).
- **Efeito**: destrava FR-002/SC-001 (first-run só pela GUI); testes da spec 009 que assumem env-ausente→pré-flight são atualizados para a nova semântica com o caso env-presente preservado.

## Q2 — Modelo de ownership do daemon antes de qualquer spawn shipped (NC-2)

- **Pergunta**: filho da GUI, unidade `systemd --user` gerada pela GUI, ou daemon externo continua sendo o modelo?
- **Estado da evidência**: `[EV]` spike na sessão do assess — `systemd-run --user` com `EnvironmentFile` `0600` sobe o `rcd` com auth por env (401 sem auth, 200 com), para limpo com `stop` e libera a porta; filho via env-pass tem falhas herdadas do padrão de teste (órfão no crash, segredo em `/proc/<pid>/environ`).
- **Resolução (default registrado)**: **spike-gate T001 decide com prova executada** — unidade de usuário gerada pela GUI é a primeira candidata (singleton da porta pelo socket/serviço, segredo em arquivo `0600` referenciado pela unidade, nunca argv); filho supervisionado só entra se provar equivalência (sem órfão, sem segredo em env legível, parada limpa). Sem prova, não shipa spawn.
- **Efeito**: destrava FR-004; o critério de passagem do spike é o das Assumptions da spec.

## Q3 — Versão/contrato do binário provisionado (NC-1)

- **Pergunta**: qual binário a provisão instala, e como o cliente escolhe o contrato sem env manual?
- **Estado da evidência**: `[EV]` — upstream publica zips por versão com `SHA256SUMS` oficial (v1.76.1 conferida na sessão: `rclone-v1.76.1-linux-amd64.zip`, sha256 `76e009a1…`); o binário stock **não** implementa `/vfs/file-status` (404 medido no spike), logo status degrada para `Unavailable` como já ocorre com binário de distro — sem regressão, e a seleção de contrato para o pin é provada contra daemon real no gate.
- **Resolução (default registrado)**: pinar a última estável verificada na implementação (constante versão+SHA-256 no adapter infra), derivar o contrato da versão pinada conforme medido no spike, e manter env `RCLONE_RC_CONTRACT` como override explícito. Canal latest sem pin é rejeitado por desenho.
- **Efeito**: destrava FR-003/FR-006; troca de pin vira bump revisado (versão+checksum juntos, nunca soltos).
