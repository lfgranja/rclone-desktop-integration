# Evidência do eixo `persistencia-daemon`

- **Pergunta decisória**: se o daemon RC subido pela UI sobrevive ao fechamento do app (ou ao logout), o que quebra e o que melhora?
- **Responsável**: subagente de evidência (somente leitura), 2026-12-17
- **Selos**: [EV] verificado na fonte acessada · [NV] não verificado · [INF] inferência-síntese do agente

## Achados

1. [EV] `specs/010-zero-terminal-setup/spec.md:22` (US1-3): fechar o app encerra o daemon subido **nesta sessão**; a unit só é iniciada, "nunca habilitada para login".
2. [EV] `spec.md:67` (FR-004, emenda pós-ACR PR #621 B1): `systemctl --user start` (nunca `enable`); hook de fechamento para o daemon da sessão; daemon manual/adotado "nunca morto nem disputado" ⇒ dois regimes distintos (próprio vs adotado).
3. [EV] `spec.md:82` (SC-002): "o daemon subido na sessão não sobrevive ao fechamento (hook de janela) e a unit não é habilitada para login" ⇒ persistir viola critério de sucesso escrito.
4. [EV] `libs/infra/src/rc/daemon.rs:4-8` (doc) e `:200-207`: `start` puro, sem `[Install]`/`WantedBy`; unit em `:32-45`.
5. [EV] `apps/desktop/src-tauri/src/main.rs:105-109` e `:214-218`: `WindowEvent::Destroyed` → `stop_daemon_started_this_session()` nos dois modos (pré-flight e pronto).
6. [EV] `apps/desktop/src-tauri/src/commands/setup.rs:209-214` (marca "subido nesta sessão" só após start OK), `:223-233` (flag `AtomicBool` process-local), `:238-248` (stop só com a flag marcada).
7. [EV] Adoção por porta: `setup.rs:176-181` (doc), `:265-267` (`port_status == "accepting"` ⇒ `adopted`); limite em `spec.md:58` (adota por porta + credencial local; daemon com credencial divergente não é sondado ⇒ 401 honesto depois).
8. [EV] Prosa estale: `specs/010-zero-terminal-setup/plan.md:34` ainda lista `enable --now` nos argv; o código (`daemon.rs:205`) e `converge.md:34` o desmentem ⇒ confiar no código + Adendo 2.
9. [EV] Testes: `libs/infra/src/rc/daemon.rs:250-266` assere ausência de `WantedBy`/`[Install]` (falharia se habilitasse; não falharia se o serviço apenas continuasse rodando); `apps/desktop/src-tauri/src/commands/setup.rs:604-626` (precondition/adopted), `:651-706` (códigos fechados, inclui `not_running`), `:708-719` (flag de sessão marca/limpa).
10. [EV] Frontend: `apps/desktop/src/lib/stores/tests/setup_store.spec.ts:37-43`, `apps/desktop/src/lib/api/tests/setup.spec.ts:118-122`, e2e `apps/desktop/tests/e2e/first_run_setup.spec.ts:64-79`.
11. [EV] Nenhum teste exercita o hook de fechamento (`stop_daemon_started_this_session` só aparece em `main.rs:35,107,216` e na definição `setup.rs:238`) ⇒ "parar ao fechar" é garantido só por código; se o app perguntasse ao fechar, nenhum teste existente falharia.
12. [EV] Identidade: `UNIT_NAME = "rclone-desktop-integration-rcd.service"` (`daemon.rs:28`), path `~/.config/systemd/user/…` (`:100-111`), envfile `rcd.env` sob a raiz de credencial (`:113-115`, removido no stop `:225-230`); credencial lida do disco a cada uso (`main.rs:55-67`, `daemon.rs:117-137`); porta padrão 5572 (`setup.rs:26`, `http_client.rs:26`).
13. [INF] Crash/SIGKILL não dispara `Destroyed` ⇒ daemon órfão e `rcd.env` (segredo em claro 0600) permanece; a próxima abertura o adota sem marcá-lo como próprio.
14. [INF] "Sobreviver ao fechar o app" ≠ "sobreviver ao logout": sem `[Install]` não há restart de login; o user manager encerra serviços no fim da sessão sem linger.
15. [INF] Duas instâncias: não há single-instance; se A subiu e B adotou, fechar A para o daemon de B (flag por processo, unit global).
16. [EV] Exposição RC = execução de código como o usuário do rclone (`core/command`, `config/dump`, escrita de arquivos) — https://rclone.org/rc/ (seção Security) ⇒ mais tempo de pé = janela maior.
17. [EV] Contexto de produto: `rcd` é servidor de controle remoto e GUIs são clientes (https://rclone.org/commands/rclone_rcd/, https://rclone.org/rc/); rodar como serviço persistente é padrão do ecossistema.
18. [EV] `converge.md:18` registrou "sobrevive ao fechamento" e `converge.md:34` a declarou **superseded** pelo Adendo 2 após o B1 do ACR; não há posição nova pós-#621.
19. [INF] Perguntar ao fechar: o hook atual é síncrono e silencioso (`state.rs:600-610`); um diálogo exigiria `CloseRequested` + `prevent_close`, UI nova e testes nos dois modos.

## Pontos que precisam de decisão do orquestrador

- Persistir entre aberturas do app vs. parar no fechamento (hoje).
- Distinguir "sobrevive ao fechar" de "habilita no login" (linger/`[Install]`) ou manter ambos proibidos juntos.
- Comportamento com duas instâncias do app e refcount de posse.
- Perguntar no fechamento vs. parada silenciosa.
- Reuso da unit/envfile por daemon persistente (rotação de segredo) e adoção com credencial divergente.
