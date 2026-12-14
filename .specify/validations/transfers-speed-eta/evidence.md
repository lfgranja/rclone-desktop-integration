# Ciclo 172 — velocidade e ETA por transferência

**Data:** 2026-12-14 (UTC).
**Head-base:** `dev@bc25e34` (merge #545).
**Escopo:** campos de taxa do `TransferView` de ponta a ponta (domínio → adaptador → DTO → validação TS → painel); store, gesto Parar e semântica de snapshot intocados.

## 1. Base de spec

FR-006 lista "(nome, percentual e/ou bytes, estado — somente o que a resposta fornecer)".
Interpretação registrada append-only no `converge.md` da spec 006: os campos enumerados são
piso e a cláusula final governa os demais campos **da mesma primitiva** (`/core/stats`
já devolve `speed`/`eta` por transferência — payload capturado nos ciclos 167–168, ex.:
`{"speed":1546640.458...,"eta":3,...}`). Nada além da primitiva existente é consultado.

## 2. Desenho `[EV]`

- Domínio: `TransferView` ganha `speed_bps: Option<u64>` e `eta_seconds: Option<u64>`
  (construtores existentes os deixam `None`; `with_speed_and_eta` anexa quando o adaptador
  os deriva). Acessores simples, sem lógica nova no modelo puro.
- Adaptador: `speed` só entra como finito em `0..=1e15`, arredondado a B/s inteiros por
  formatação decimal (sem casts float→int, no espírito de `json_percentage`); acima do teto
  ou não-finito/negativo/string ⇒ `None`. `eta` entra só como inteiro via `json_u64`
  existente (float/string ⇒ `None`).
- DTO: ambos com `skip_serializing_if = "Option::is_none"`, no estilo dos vizinhos.
- `parity.ts`: `optionalNonNegativeInteger` para os dois campos (rejeita float, negativo e
  não-número — payload inteiro inválido, padrão da casa).
- Painel: `describeTransfer` anexa `${formatBytes(speed)}/s` quando `speed > 0` e
  `~${eta}s` quando `eta > 0`; zero/ausente não renderiza nada (nenhum número fabricado).

## 3. RED → GREEN `[EV]`

RED de igualdade no payload real capturado (antes da expectativa nova):
`speed_bps: Some(1546640), eta_seconds: Some(3)` produzidos vs. `None` esperados —
`23 passed; 1 failed`.

| Suíte | Resultado |
|---|---|
| `cargo test -p rclone-infra --locked --test http_parity_actions` | 25 passed — payload real pinado com velocidade/ETA; caso novo `transfer_snapshot_drops_malformed_speed_and_eta` (string/negativo/float/acima-do-teto ⇒ `None`; `12.9 → 13`; zero preservado como `Some(0)`) |
| `cargo test -p rclone-infra --locked --test real_rcd_integration -- --ignored` | 5 passed — o teste de cópia em curso agora aguarda a linha com vínculo **e** `speed > 0` + `eta` presentes, contra o daemon real com `--bwlimit` |
| vitest parity + panel + store | 20 passed — passthrough de `speed_bps`/`eta_seconds`; float/negativo rejeitam; painel mostra `1.5 MiB/s` e `~3s`, e nada para zero (`~0s`/`0 B/s` ausentes) |
| `svelte-check` / `clippy -D warnings` (infra+domínio) | 0 / limpo |

## 4. Captura de tela: dispensada (mesma justificativa do ciclo 171)

A ordem de venue do roteiro veda screenshot de mock como evidência anexada e pede o app real;
este painel real exigiria daemon ao vivo + janela Tauri dirigida (smoke da CI não o dirige;
`[NV]`). O comportamento está pinado em três camadas determinísticas (adaptador contra
payload real capturado, validação TS, renderização SSR). Oportunidade registrada no ciclo
171 segue válida: estender o smoke da CI para dirigir o painel com `rcd` fixture.

## 5. Fronteira

- `eta` é a estimativa do daemon no instante da amostra (segundos inteiros, sem suavização
  nossa); pode oscilar entre snapshots — é o que a primitiva fornece, exibido como `~`.
- Velocidade é instantânea do daemon arredondada a B/s inteiros; `speedAvg` não é exibido.
- Fork do rclone: `[NV]` neste caminho (mesma primitiva `/core/stats` dos ciclos 167–168).
- Erro de cópia assíncrona continua sem superfície própria (follow-up nomeado; exigiria
  campo de falha no snapshot, fora desta fatia).
