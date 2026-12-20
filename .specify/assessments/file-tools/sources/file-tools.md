# Sources — eixo: ferramentas de arquivo (check, hashsum, size, copyurl)

- **Pergunta decisória**: que evidência separa `go` de `defer/kill` para expor essas ferramentas como botões com relatório?
- **Executado por**: subagente de pesquisa (evidência apenas; síntese no research.md), 2026-12-20.
- **Selos**: `[EV]` = docs/código citados; `[NV]` = não confirmado. O daemon é o fork MDMV pinado; presença dos endpoints no fork é `[NV]` até teste ao vivo.

## Veredito por ferramenta

| Ferramenta | Endpoint RC | Execução | Veredito | Evidência decisiva |
|---|---|---|---|---|
| `size` | `operations/size` (`fs`) | job; `_async` p/ árvores grandes | **go** | 1 parâmetro, saída `{count, bytes, sizeless}`, read-only, parável. Cuidado: `sizeless > 0` torna `bytes` parcial. |
| `hashsum`/`hashsumfile` | `operations/hashsum` (`fs`, `hashType`), `hashsumfile` (`fs`, `remote`) | job; `_async` com `download` | **go com rótulo de incompletude** | Read-only, saída em linhas. Erros por arquivo só são logados/contados: pode "ter sucesso" com lista incompleta. |
| `check` | `operations/check` | job; `_async` recomendado | **go com escopo** (2 paths + teto de relatório) | Exige `srcFs` **e** `dstFs`; arrays sem teto; `success=false` = diferenças, não falha; arquivos sem hash comum viram match silencioso. |
| `copyurl` | `operations/copyurl` (`fs`, `remote`, `url`) | job sempre | **defer** (ou kill sem política de URL) | Sem relatório; busca URL arbitrária do host do daemon (SSRF); download sem teto; nome vem da URL; sobrescreve por padrão. |
| `cleanup` | `operations/cleanup` (`fs`) | job | **fora do escopo/kill** como ferramenta com relatório | Remove lixeira do remote: destrutivo e sem saída. |

**Regra de separação:** `go` só quando (a) o endpoint existe no daemon servido, (b) a UI fornece a entrada, (c) a saída é capturável sem inventar, (d) é read-only ou reversível. `defer` = falta pré-requisito nomeado; `kill` = sem relatório honesto possível ou risco não mitigável.

## 1. Parâmetros, saída e sync vs job `[EV]`

Toda chamada RC é um job (`job/N`); `_async: true` devolve `{jobid, executeId}`; `job/status` devolve `output`, `finished`, `success`, `error`; jobs concluídos expiram em **60 s** (`--rc-job-expire-duration`); `_filter`/`_config` por chamada.

- `check`: `srcFs`, `dstFs`; `oneWay`, `download`, trio `checkFile*`, flags de relatório (`combined`, `missingOnSrc/Dst`, `match`, `differ`, `error`), `size_only`, `_filter`. Retorna `hashType`, `status`, `success` + arrays. **Nunca** devolve erro HTTP.
- `hashsum`: `fs`, `hashType` (obrigatório), `download`, `base64` → `hashsum` (linhas), `hashType`.
- `hashsumfile`: `fs`, `remote`, `hashType`, `download`, `base64` → `hash`, `hashType`.
- `size`: `fs` → `count`, `bytes`, `sizeless` (doc omite `sizeless`; código devolve desde v1.75.2).
- `copyurl`: `fs`, `remote`, `url`, `autoFilename` (+ `noClobber`, `headerFilename` não documentados). **Nada** em sucesso.
- `cleanup`: `fs`. Nada; remove a lixeira.

**No app:** `IO_TIMEOUT = 5 s` em toda troca HTTP (`http_client.rs:28`), exceção só do `continue` do OAuth (600 s). Um síncrono >5 s sem dados estoura o read timeout → `Unavailable`, **mas o job continua no daemon sem id conhecido** (órfão). Logo `_async` é obrigatório para qualquer coisa não trivial; o padrão já existe para `operations/copyfile` (`_async`, `track_copy_job`, `job/status`, `job/stop`).

## 2. Relatório sem inventar números

Recomendação: **painel inline** ("Ferramentas" no aside), não modal (não há modal no design system; o copy-picker é div `role="dialog"`, o DaemonClosePrompt é `alertdialog`; relatório é consulta, não decisão bloqueante).
Regras de honestidade (spec 006 "indisponível explícito, nunca zeros inventados"; constituição "nunca apresenta valor antigo como atual"):
- Renderizar só campos presentes; ausente → "indisponível", nunca `0`.
- Contagem = length do array completo capturado; com corte, "mostrando 100 de 12.345".
- Zero ≠ desconhecido: sucesso com arrays vazios → "0 diferenças"; job expirado → "relatório indisponível (expirou no daemon)".
- `size` com `sizeless > 0` → "total de bytes é mínimo".
- `hashsum` rotulado "N linhas de hash" (não "N arquivos verificados").
- `check`: `status`/`success` como resultado; avisar que arquivos sem hash comum contam como iguais.
- Carimbar horário, `jobid`/`executeId` e parâmetros; nunca exibir erro cru do daemon.

## 3. `copyurl`: SSRF e limites `[EV]`

URL arbitrária (`http.NewRequestWithContext` + `fshttp.NewClient`, sem allowlist de host, redireciona ~10 [INF]); SSRF: o fetch parte do host/rede do daemon → `127.0.0.1` (inclusive o RC se `--rc-no-auth`), LAN, `169.254.169.254`; DNS rebinding não mitigado; a doc de segurança do RC diz que o RC equivale a shell como o usuário (ampliação de **rede**, não de privilégio local); CVEs de SSRF em busca não confirmados no changelog `[NV]`.
Sem teto de tamanho (streaming; `--max-transfer` off; `--timeout` 5m idle); nome do destino = `path.Base` da URL final (só `.` e `/` rejeitados; `..` não; backend `[NV]`); sobrescreve (`noClobber` default false); sem relatório.
Mitigação mínima se `go`: só `https`, bloquear loopback/privado/link-local após resolver DNS (difícil contra rebinding), destino explícito, `noClobber`, `max_transfer`, `job/stop`, erros fixos sem eco de URL.

## 4. `check` pede dois paths? `[EV]` Sim

`srcFs` + `dstFs` (ou o trio `checkFile*`). Hoje o app tem `PathManager` (paths locais do mount em texto livre) e `RemoteManager` (nomes de remotes); **não existe navegador de arquivos**. Mínimo honesto: formulário com dois campos (`remote:caminho` validado contra `listremotes`, ou path local), opções e relatórios selecionáveis.

## 5. Opções de design

1. Painel mínimo read-only (`size` + `hashsumfile`) no aside, 1 caminho, relatório inline (menor superfície).
2. Job-cêntrico no TransfersPanel (card expansível; reusa `job/stop`; exige lista própria de jobs de ferramenta).
3. Diálogo não-modal por ferramenta (padrão copy-picker) com relatório em store de sessão.
4. Workspace "Ferramentas" com abas/ tabelas (melhor p/ relatórios grandes).
5. Fatia por risco: `size` → `hashsum` → `check` → `copyurl` só com política estrita (ou kill).

## 6. Riscos `[EV]`

Timeout de 5 s = job órfão; relatório expira em 60 s (capturar `output` antes e guardar app-side; hoje só ids); relatório sem teto (arrays de MB; cliente lê tudo sem limite); incompletude silenciosa de hashsum/check; `size` enganoso; `copyurl` (SSRF/teto/sobrescrita/nome/`..`); `_filter`/`_config` podem ler arquivos locais; `fs=/` dá o FS local do daemon; fork `[NV]`; payload não confiável (validar shape).

## 7. Fontes (acesso 2026-12-20)

1. RC API · https://rclone.org/rc/ · 2. rclone check · https://rclone.org/commands/rclone_check/ · 3. rclone hashsum · https://rclone.org/commands/rclone_hashsum/ · 4. rclone size · https://rclone.org/commands/rclone_size/ · 5. rclone copyurl · https://rclone.org/commands/rclone_copyurl/ · 6. rclone flags · https://rclone.org/flags/ · 7. rclone changelog · https://rclone.org/changelog/ · 8. `fs/operations/rc.go` · https://raw.githubusercontent.com/rclone/rclone/master/fs/operations/rc.go · 9. `fs/operations/operations.go` · https://raw.githubusercontent.com/rclone/rclone/master/fs/operations/operations.go · 10. `fs/operations/check.go` · https://raw.githubusercontent.com/rclone/rclone/master/fs/operations/check.go · 11. `fs/rc/jobs/job.go` · https://raw.githubusercontent.com/rclone/rclone/master/fs/rc/jobs/job.go · 12. repo `libs/infra/src/rc/http_client.rs` · 13. repo `TransfersPanel.svelte`, `PathManager.svelte` · 14. AGENTS.md · 15. `specs/006-max-parity-experience-rclone/spec.md` · 16. `libs/infra/src/rc/provision.rs`.
