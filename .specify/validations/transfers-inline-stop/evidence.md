# Ciclo 171 — Parar inline por transferência

**Data:** 2026-12-14 (UTC).
**Head-base:** `dev@cdba32d` (merge #542).
**Escopo:** vínculojob↔transferência de ponta a ponta (domínio → adaptador → DTO → validação TS → painel); store e semântica de parada intocados.

## 1. Desenho `[EV]`

- `TransferView` (domínio) ganha `job_id: Option<String>` — a entidade `TransferJobView` da
  spec 006 já previa o "identificador opaco do daemon". `new(...)` segue existindo (sem
  vínculo); `new_with_job_id(...)` constrói o vínculo. Nenhum outro chamador muda.
- O adaptador deriva o id **uma vez** por entrada, do `group: "job/N"` canônico — o mesmo
  valor que alimenta `running_jobs` — e o grava na linha. Grupo custom/ausente ⇒ `None`
  (nenhum id fabricado, comportamento do ciclo 167 preservado).
- DTO expõe `job_id` com `skip_serializing_if = "Option::is_none"`, no mesmo estilo dos
  demais campos opcionais.
- `parity.ts` valida a carga não-confiável: `job_id` ausente ou string não-vazia passa;
  qualquer outro tipo (número, booleano, string vazia) rejeita o payload inteiro, no mesmo
  padrão dos demais campos.
- Painel: linha com `job_id` ganha botão **Parar** próprio, reusando o `stop()` existente
  (mesma disciplina de `stoppingJobId`/erro fixo). Linha sem vínculo não ganha botão; a
  lista de jobs em execução permanece como estava (jobs sem linha visível continuam
  paráveis). O store não muda — `cloneSnapshot` já espalha a entrada.

## 2. RED → GREEN `[EV]`

RED de igualdade no adaptador (expectativa antiga `job_id: None` vs. vínculo real
`Some("2")`): `23 passed; 1 failed` em `http_parity_actions` antes de atualizar a expectativa.

| Suíte | Resultado |
|---|---|
| `cargo test -p rclone-infra --locked --test http_parity_actions` | 24 passed — payload real com `job_id: Some("2")`; dedupe pina `job_id` por linha (`7,5,5,None×6`) |
| `cargo test -p rclone-infra --locked --test real_rcd_integration -- --ignored` | 5 passed — o teste do ciclo 167 agora confere a linha em curso **sob o job emitido** (`entry.job_id() == Some(job_id)`) contra o rclone real |
| `cargo test -p rclone-domain --locked` | verde (construtor novo sem quebra de chamadores) |
| `vitest` parity + panel + store | 20 passed — `job_id` válido passa; `true`/`""` rejeitam; painel renderiza Parar inline só na linha vinculada (2 botões com lista de jobs; 1 sem o vínculo) |
| `svelte-check` | 0 errors, 0 warnings |
| `clippy -p rclone-infra -p rclone-domain -- -D warnings` | limpo |

## 3. Captura de tela: dispensada com justificativa

O botão novo é superfície de UI. A venue de captura mock (`?mock=1` + `__transfersPanel`
via Playwright) existe neste repo e foi o que os ciclos de design usaram — mas a ordem de
venue do roteiro (Anexo B) veda screenshot de mock como evidência anexada e pede captura do
app real em desenvolvimento. Para este painel, o app real exigiria daemon ao vivo + janela
Tauri dirigida, e o smoke de janela da CI não dirige o painel de transferências; abrir
janela interativa neste host é foreground sem consentimento registrado. Diante disso a
captura foi dispensada e o comportamento está pinado deterministicamente em três camadas —
adaptador (vínculo por linha contra payload real), validação TS (aceite/recusa) e
renderização SSR do componente (botão presente só com vínculo, na linha certa) — mais o
fluxo de parada já testado no store desde o ciclo 142. Oportunidade de automação futura:
estender o smoke Tauri da CI para dirigir o painel com um `rcd` fixture e capturar aí.

## 4. Fronteira

- Sem vínculo (grupo custom, daemon sem `group`, fake antigo) a linha não tem Parar — o job
  continua parável pela lista de jobs em execução, como hoje.
- Múltiplas linhas do mesmo job mostram um Parar cada (todas param o mesmo job; o gesto é
  idempotente no efeito).
- Fork do rclone: `[NV]` neste caminho (a derivação consome o mesmo `group` comum).
