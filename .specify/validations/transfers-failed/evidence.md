# Ciclo 175 — superfície de falha de cópias assíncronas

**Data:** 2026-12-14 (UTC).
**Head-base:** `dev@2181e2b` (merge #552).
**Escopo:** `failed_jobs` de ponta a ponta (domínio → adaptador → DTO → validação TS → painel → mock); semântica de concluídos/parada preservada.

## 1. Sonda `[EV]`

`rclone rcd` v1.75.2 (fedora 44, loopback `127.0.0.1:5584`), cópia async de objeto
inexistente: `jobid 2` aceito; `/job/status` após 1 s ⇒
`{"finished":true,"success":false,"error":"object not found","id":2}`.
Contraste com o ciclo 168: parada via `/job/stop` ⇒ `error:"context canceled"`.

Antes deste ciclo, o probe classificava os dois como "terminated" e os descartava:
a cópia que falhava **sumia em silêncio** (só o gesto síncrono devolvia erro).

## 2. Desenho `[EV]`

- Domínio: `TransferSnapshot` ganha `failed_jobs` (builder `with_failed_jobs`; construtores
  existentes defaultam vazio — nenhum chamador quebra).
- Adaptador: sonda distingue quatro destinos — `Completed` (sucesso),
  `Terminated` (erro), `Malformed` (200 sem veredito booleano), `Gone` (job expirado),
  `StillRunning`/`Transient` (retém). `Terminated` vai para `failed_jobs` **exceto**
  quando o id está no conjunto `stopped` (tetos de 50, FIFO) que `job_stop` registra
  ao parar com sucesso — o gesto do usuário nunca vira "falhou". Retenção de sessão
  como a de concluídos; reemissão de id limpa os três registros (concluído/falhado/parado).
- **Texto de erro do daemon nunca é armazenado nem exposto** — só ids; o painel imprime
  a palavra fixa da casa ("falhou"), conforme o FR-005 (mensagem fixa, sem caminho interno).
  Veredito parcial (`finished:true` sem `success` booleano) não é falha — cai em `Malformed`.
  O gesto Parar é reconhecido em qualquer 2xx (mesmo corpo não-JSON), e a decisão sobre
  parada é tomada sob lock fresco no instante da classificação (não de um snapshot pré-sonda).
- DTO/TS/painel espelham `finished_jobs`: lista sempre presente no payload, validação
  `isStringArray`, seção **Falharam** sob **Concluídos**, mock/clone cientes do campo
  (parar no mock não marca falha nem conclusão, como no cliente real).

## 3. RED → GREEN `[EV]`

| Suíte | Resultado |
|---|---|
| `cargo test -p rclone-infra --locked --test http_parity_actions` | 29 passed — casos acima + `partial_finished_verdict_drops_job_unreported`, `non_json_stop_success_still_records_the_stop`, `reissued_id_clears_previous_stop_record` (rodada ACR) |
| `cargo test -p rclone-infra --locked --test real_rcd_integration -- --ignored` | 6 passed — novo `real_rcd_failed_copy_appears_as_failed` (origem inexistente cai em `failed_jobs` em ≤10 s e permanece); teste do ciclo 167 reforçado: parado **por este cliente** fora de `finished` **e** de `failed` |
| vitest parity + panel + store | 20 passed — passthrough de `failed_jobs`; `[7]` rejeita o payload; painel renderiza **Falharam** com o id; fixtures tipadas completas |
| clippy `-D warnings` (infra+domínio) | limpo (incl. correção de raw-string desnecessária no teste novo) |

## 4. Fronteira

- O conjunto `stopped` só conhece paradas feitas **por esta instância** do cliente;
  uma parada feita por outro processo/cliente ainda classifica como falha (o daemon
  não distingue — a sonda só vê `finished && !success`).
- Sem nenhuma sondagem dentro da janela de expiração do daemon (~1 min), a falha é
  descartada como `Gone` — mesma fronteira temporal das conclusões desde o ciclo 168.
- Fork do rclone: `[NV]` neste caminho.
