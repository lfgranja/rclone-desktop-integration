# Sources — eixo: limitador de banda (`core/bwlimit`)

- **Pergunta decisória**: que evidência separa `go` de `defer/kill` para expor o limite de banda em runtime?
- **Executado por**: subagente de pesquisa (evidência apenas; síntese no research.md), 2026-12-20.
- **Selos**: `[EV]` = docs/código/sonda citados; `[NV]` = não confirmado.

## Resposta decisiva

O que separa as decisões não é a documentação (já prova o endpoint upstream), e sim: (1) **sonda ao vivo no fork pinado** (`core/bwlimit` responde consulta e round-trip `1M:100k`); (2) **decisão de persistência**: aceitar limite *runtime-only* evita a ADR 0008. `go` se a sonda passar e runtime-only for aceito; `defer` se persistência for exigida ou o fork não expuser; `kill` só se o produto exigir granularidade por job/remote/mount (o rclone não oferece: limite é global).

## (1) Parâmetros e retorno `[EV]`

- `core/bwlimit` (POST JSON, síncrono). Parâmetro único `rate` (string, opcional): ausente = consulta; presente = aplica. Formato de `--bwlimit`, **exatamente uma entrada**: `BANDWIDTH` ou `UP:DOWN`, cada lado `N[.N][B|K|M|G|T|P]` ou `off`.
- Timetable **não** é aceito via RC (`need exactly 1 bandwidth setting`); uma entrada única com dia da semana é aceita e o horário ignorado (a UI deve proibir essa sintaxe).
- Retorno sempre `{rate, bytesPerSecond, bytesPerSecondTx, bytesPerSecondRx}`; `rate` é canônico e lossy (`1M`→`"1Mi"`, `0.5M`→`"512Ki"`, `off`/`0`→`"off"`); `bytesPerSecond` = `-1` se um lado off, senão `max(Tx,Rx)`; desligado = todos `-1`; erro = HTTP 500 `{"error":"bad bwlimit: ..."}`.
- **A doc está desatualizada**: o RC docs mostra `1M`/`Rx: 131072`; o binário 1.76.1 retorna `"1Mi:100Ki"`/`102400`. Não copiar exemplos dos docs para testes.

## (2) Escopo `[EV]`

Global do daemon (token bucket de pacote), não por job/remote/mount; ncw confirma que `--bwlimit` no mount vale para todos os upstreams; vale pela duração do processo. O app roda um `rcd` por usuário sem `--bwlimit`. `core/stats` não reporta o limite. Comunicar no próprio controle: "Limite global do rclone" + "afeta todos os mounts e transferências deste daemon"; separado da cota no painel; inexistente em pre-flight.

## (3) Validação e unidades `[EV]`

Bytes por segundo (não bits); unidades binárias (`K`=Ki); ordem upload:download; `off` e `0` desligam (`0`→off). Regex estrita no cliente rejeitando timetable; servidor é autoridade final e o retorno canônico deve ser exibido. Erro do servidor não chega à UI hoje (`response_body` colapsa não-2xx em `Unavailable`, `http_client.rs:1190`) - reforça validação local; nunca exibir texto Go cru.

## (4) Persistência e ADR 0008 `[EV]`

Runtime apenas (memória do daemon; reinício volta a off). ADR 0008: só tema em `localStorage`; preferência nova exige fiar o `FileStateStore` em ciclo próprio; `Preference` tem 6 campos, nenhum de banda. v1 com cópia clara "vale até o daemon reiniciar"; "lembrar limite" é decisão separada. `[NV]` no fork: ticker de timetable pode sobrescrever valor do RC se o daemon subiu com agenda (forte no upstream).

## (5) Opções

A controle no header do TransfersPanel (presets + custom, consulta ao abrir/após aplicar) · B chip global na StatusBar com popover · C somente leitura primeiro · D seção "Rede" em Preferências futura · E rejeitada (por mount - induziria a erro).
Evidência favorece **B para escopo** ou **A+C** como fatia mínima; D se houver tela de settings.

## (6) Riscos `[EV]`

Efeito global inesperado; confusão com cota; bits × bytes; erro opaco; fork `[NV]`; timetable; retorno lossy (usar `bytesPerSecondTx/Rx`); `bytesPerSecond` enganoso; não pollar a cada 2 s; persistência percebida.

## (7) Fontes

| ID | Título | URL | Data |
|---|---|---|---|
| S1 | RC docs (`core/bwlimit`) | https://rclone.org/rc/ | acesso 2026-12-20 |
| S2 | rclone docs (`--bwlimit BwTimetable`) | https://rclone.org/docs/ | acesso 2026-12-20 |
| S3 | `fs/accounting/token_bucket.go` | https://raw.githubusercontent.com/rclone/rclone/master/fs/accounting/token_bucket.go | master 2026-12-20 |
| S4 | Fórum "Union mount --bwlimit" (ncw) | https://forum.rclone.org/t/union-mount-bwlimit/24760 | 2021-06-10 |
| S5 | Sonda local `rclone v1.76.1` (`rclone rc --loopback core/bwlimit ...`) | evidência local | 2026-12-20 |
| S6 | Repo (read-only): `http_client.rs`, `provision.rs`, `TransfersPanel.svelte`, `parity.ts`, ADR 0008, AGENTS | repositório local | acesso 2026-12-20 |
| S7 | Fórum "Rclone mount bwlimit?" (pista) | https://forum.rclone.org/t/rclone-mount-bwlimit/14015 | `[NV]` |
