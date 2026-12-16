# Converge: zero-terminal-setup (010) — tranche 1

**Data**: 2026-12-15 · append-only · **Tranche 2 (wizard OAuth, T009–T011) registra seu converge ao fechar.**

## Convergência FR → evidência (tranche 1)

- FR-001 (ações de conserto pela GUI): T005+T006 — 4 comandos `setup_*` com registro triplo nos dois modos; primeiro uso inteiro por botões provado no e2e mock (`first_run_setup.spec.ts`, passo 6 do roadmap).
- FR-002 (credencial gerada só no Rust, no-clobber, raiz efetiva): T003 (`write_credential_no_clobber`, `effective_credential_root`) + T005 (startup usa a mesma resolução; env presente = comportamento shipped byte-a-byte).
- FR-003 (provisão pinada per-user verificada): T004 — v1.76.1 + SHA-256 commitado, extração e instalação atômica; binário existente nunca substituído (`already_present`).
- FR-004 (supervisão sem segredo em argv/env): T001 spike-gate 8/8 PASS + T004 (`systemd --user`, unit+envfile `0600` gerados) + T005 (adoção por porta aceitando; parada explícita só da unit gerada).
- FR-005 (handlers mínimos auditáveis): pré-flight = `setup_diagnostics` + 4 ações de setup; pronto = comandos atuais + diagnostics + 4 ações. Diff de handler/capabilities/`build.rs` no PR para a ACR.
- FR-006 (contrato derivado): env explícita manda (inválida ⇒ Fork shipped); sem env, binário provisionado per-user ⇒ Upstream; demais casos ⇒ Fork. Binário stock sem `/vfs/file-status` degrada como hoje.
- FR-008 (falhas nomeadas): codes fechados `{ok, code}` mapeados 1:1 no frontend (`ACTION_ERROR_TEXT`), incluindo `checksum_mismatch`, `download_failed`, `unsupported_arch`, `systemd_unavailable` e `endpoint_invalid`.
- FR-007/SC-005: **tranche 2** — wizard OAuth assíncrono em ciclo seguinte sob esta spec (T009–T011); nada dele entrou nesta leva.

## Residuais declarados (não bloqueiam validate da tranche 1)

- A unit `systemd --user` é um serviço de usuário habilitado: **sobrevive ao fechamento do app** (comportamento de serviço, não de filho). A parada é explícita pelo botão "Parar daemon"; daemon manual preexistente nunca é parado nem disputado. Esta leitura substitui a frase literal "parar ao fechar" da FR-004 e fica registrada para a ACR confirmar.
- Adoção de daemon manual é só por porta aceitando + credencial local válida; credencial divergente no daemon manual não é sondada — emerge como 401 honesto no caminho pronto.
- `[NV]`: download+instalação ponta-a-ponta contra a rede em CI; daemon supervisionado através da janela WebKitGTK real; contrato do binário pinado além da degradação `Unavailable` já medida no stock.
- Após o conserto no pré-flight, entrar no painel principal exige fechar/reabrir o app (sem restart embutido nesta tranche) — fricção conhecida, nomeada na UI.

## O que NÃO entrou (fronteira)

Elevação GUI (`pkexec`/sudo), binário embutido/sidecar, leitura/parse de `rclone.conf`, autofill de parâmetros/valores, colar token como caminho primário, wizard bloqueante, segredo em env de processo/argv/`localStorage`, bump de versão (leva de release própria).

## Adendo 2026-12-15 (supply-chain, achado do verify)

- A stack TLS inicial (`reqwest/rustls`) puxava `ring`/`rustls-webpki`/`untrusted` (ISC), `webpki-roots` (CDLA-Permissive-2.0) e `zstd-sys` (BSD-2-Clause) — fora da política de licenças do repo (`deny.toml`), sem editar a política: trocada para `native-tls`.
- `zip 2.6.1` estava sob 6 advisories RUSTSEC (fix só no major 9): atualizado para `zip 9.9.0` com `deflate-flate2` + `flate2/rust_backend` (miniz_oxide), removendo `zlib-rs` (licença Zlib) da árvore. `serde 1.0.229` yanked saiu pela resolução atualizada. `cargo deny` (bans/licenses/sources) e `cargo audit` verdes nos dois locks sem nenhuma licença nova na política.

## Adendo 2 (2026-12-15) — rodada ACR PR #621 B1 + advisories

- **B1 corrigido no código** (não só no papel): a unit deixou de ser habilitada (`enable --now`/`WantedBy` removidos; agora `start` puro, sem `[Install]`), o bridge marca o daemon subido **nesta sessão** e o hook de fechamento da janela (nos dois modos) o para; daemon adotado/manual nunca é parado pelo shutdown. A spec foi emendada em US1-3/FR-004/SC-002 com essa semântica; o residual "unit sobrevive ao fechamento" acima fica superseded por este adendo.
- **Escopo deny/audit corrigido** (advisory 1): os PASSes de `cargo deny`/`cargo audit` do verify valem para o **lock raiz** do workspace. O lock do crate Tauri carrega resíduos **pré-existentes em `origin/dev`** (licenças MPL-2.0/Zlib/LLVM-exception da stack GTK/WebKit e warnings yanked de `serde 1.0.229`), fora do escopo desta leva e sem licença nova introduzida pelo PR. Pela unificação de features, o build Tauri pode manter `zlib-rs` no `flate2` via outras features — o gate raiz é o normativo do verify.
- **Advisory 2**: SC-001 consta como PASS-mock + spike real (parcial), não como first-run ponta-a-ponta provado (download/WebKit `[NV]`).
- **Advisory 9**: contrato derivado é heurística por **presença** do executável per-user (não prova de que é o pin); degradação honesta, env presente sempre manda.
- Advisories 3–8 endereçados no código: `stop` distingue `not_running` e propaga `systemd_unavailable`; `start` prova `is-active` por poll curto; download/extração com teto real de leitura e temp `create_new`; `rcd.env` removido no stop; guards de newline/caminho absoluto em unit/envfile.

## Tranche 2 (2026-12-15) — wizard OAuth guiado (T009–T011)

- FR-007 implementada: plumbing assíncrono no cliente RC (T009 — `create` com `opt`, loop de perguntas medido no spike, `continue` bloqueante em thread com timeout dedicado, polling `oauthstatus`, cancelamento `oauthstop` com cleanup do remote parcial), bridge (comandos `oauth_wizard_*` + `open_oauth_url` só no modo pronto, URL validada à origem loopback 53682 e abertura por argv fixo sem shell) e UI na RemoteManager (T010 — cartão por classe de provedor com pré-condições nomeadas, estados ocupado/erro/abandono, fallback manual só como saída nomeada quando 53682 está bloqueado).
- O spike contra `rcd` real (1.75.2) mediu o formato exato de `result` por estado — mapa JSON nas perguntas comuns, **string crua** no `*oauth-islocal` — e o `invalid_client` do Google com `client_id` vazio (pré-condição do Drive virou texto de UI). Log completo em `.specify/validations/zero-terminal-setup/wizard-spike-log.md`.
- Desvios registrados: abertura do browser por `xdg-open` filho do bridge com URL validada em vez do plugin opener do Tauri (menos superfície/deps; a permissão mínima loopback continua enforced por validação no Rust); perguntas fora do conjunto medido falham fechadas com `unsupported_step` + delete do remote parcial.
- SC-005: PASS-mock/fake + spike real até a borda do browser; login ponta-a-ponta com provedor real segue `[NV]` (exige conta/client do operador).

## Adendo 3 (2026-12-16) — rodada ACR r1 do PR #623: correções B1–B4

- **B1 (registro invertido)**: os 4 comandos do wizard estavam no handler pré-flight e faltavam no pronto — corrigido (movidos, nunca no pré-flight) + teste-guardião de paridade em `commands/oauth.rs` que enumera os dois segmentos do `main.rs`. As afirmações "somente no modo pronto" das tasks/converge anteriores passam a ser verdade neste head.
- **B2**: o corpo do `continue` final (`*oauth-do`) agora carrega os parâmetros efetivos (incl. `config_auth_no_browser=true`); o fake asserte a chave especificamente nessa requisição.
- **B3 (dono do remote parcial)**: existência do nome é checada via `listremotes` antes de qualquer create (`NameExists`); cleanup deleta somente seções criadas por este fluxo e também no cancel/timeout/erro pós-create; UI desabilita start para nome já listado.
- **B4 (corrida)**: slot da sessão reservado **antes** do drive (status durante o drive = `Running`), peek+take atômicos sob um único lock, cancel durante o drive detectado na instalação e limpo; teste concorrente real (segundo start durante o create atrasado no fake).
- Advisories: vocabulário `not_running` aceito nos dois lados do validator; provider normalizado (trim+lowercase) na borda do store e no infra; predicado de URL uniformizado (whitespace/controle nas 3 camadas); `Debug` manual redigindo `auth_url` em `WizardStatus` e no DTO; mock com fidelidade de cancel/start-concorrente/open inválido; caminhos de erro pós-spawn centralizados no cancel simétrico.

## Adendo 4 (2026-12-16) — rodada ACR r2: B1 aplicado de fato + residuais

- A rodada 2 provou executando que o B1 **não** havia entrado (edição no handler errado, mudança líquida zero) — o teste-guardião ficou vermelho e foi exatamente ele que denunciou. Correção aplicada com âncoras únicas por handler; guardião verde no crate Tauri.
- Residuais da r2 endereçados: flag `created` como `Arc<AtomicBool>` compartilhado (cancel durante o drive não perde o cleanup), `listremotes` fail-closed (`Transport` sem array utilizável), recheck de posse pós-spawn, rendezvous determinístico no teste concorrente do fake.
