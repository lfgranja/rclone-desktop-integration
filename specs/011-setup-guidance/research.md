# Phase 0 Research: decisões de implementação

**Feature**: setup-guidance-and-daemon-lifecycle · **Date**: 2026-12-17

Base de evidência: `.specify/assessments/setup-guidance-and-daemon-lifecycle/{research.md,decision.md}` (R1). Este arquivo registra apenas as escolhas de implementação que o plano precisava resolver.

## Decisões

- **D1 — Onde a pergunta de fechamento vive.** `WindowEvent::CloseRequested` com `api.prevent_close()` **somente** quando a flag `started_this_session` estiver marcada; emitir evento ao frontend, mostrar um único diálogo acessível, e responder via comando `resolve_close_decision`. O hook `Destroyed` atual continua como parada final idempotente.
  *Por quê*: hoje `Destroyed` é tarde demais para perguntar; o padrão de modal acessível já existe no frontend.
- **D2 — Orientação por código.** Mapa fechado no frontend (`Record<Code, {whatHappened, nextStep}>`) sobre o vocabulário exportado pelas APIs; teste unitário enumera a lista de códigos e falha se faltar texto. Nenhuma orientação textual nova vem do Rust.
  *Por quê*: mantém strings secret-free no backend e garante cobertura 100% testável.
- **D3 — Sonda de systemd no diagnóstico.** `setup_diagnostics` ganha `systemdAvailable: boolean`, calculado pela sonda existente (`systemctl --user show-environment`); a UI desabilita "Subir daemon" com a causa quando falso. Sem comando novo.
  *Por quê*: evita a repetição da falha sem ampliar o contrato de comandos do modo pré-flight.
- **D4 — Parada honesta.** Se `is_running()` não for determinável (systemctl inacessível): porta aceitando ⇒ `systemd_unavailable`; porta não aceitando ⇒ `not_running`. Nunca `ok:true` sem evidência.
  *Por quê*: corrige o falso sucesso shipped sem inventar estado.
- **D5 — Porta 53682 ocupada.** No erro de `continue`, consultar `oauthstatus`: se `stopped` e 53682 aceitar conexão, outro processo ocupa a porta ⇒ código fechado `oauth_port_unavailable` + orientação (liberar porta/firewall ou fallback manual). **Nunca** tentar porta alternativa.
  *Por quê*: rclone fixa `127.0.0.1:53682` (`oauthutil.go`); hoje cai em `transport` genérico.
- **D6 — Timeout de OAuth.** Ao expirar o timeout dedicado, chamar `oauthstop` (best effort) e o cleanup de remote parcial já existente antes de reportar `transport`; erro de cleanup é string fixa.
  *Por quê*: o cleanup hoje só existe no cancelamento explícito.
- **D7 — Fechamento durante OAuth.** No `CloseRequested`, se houver fluxo ativo: `oauthstop` + cleanup com teto curto; falha não impede o fechamento e não ecoa segredo.
  *Por quê*: fechar não pode deixar sessão presa nem travar a janela.
- **D8 — "Manter rodando".** Se escolhido: limpar a flag, não parar, não remover envfile; a unit **não** é habilitada; a próxima abertura adota por porta. Nenhuma preferência gravada.
  *Por quê*: VII/ADR 0008; "manter até o logout" é o máximo que o produto pode prometer.

## Alternativas rejeitadas

- Diálogo nativo em Rust: sem dependência de diálogo nativa no stack; o modal Svelte acessível já é o padrão.
- Gravar a escolha em `Preference`/`localStorage`: viola VII/ADR 0008 (fora do escopo, DEFER no R1).
- Tentar porta alternativa para o OAuth: o rclone não a suporta.
- Spawnar daemon sem systemd: derruba FR-004 sem prova do spike-gate (REJECT no R1).
