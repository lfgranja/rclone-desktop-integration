# Evidence — latency-probe (ciclo 052, 2026-12-06)

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| Sonda | fake fork flip + OCR polling manual (protótipo em `/tmp`) | transições local→remoto refletidas em 3,80s / 3,63s / 4,45s (3 reps) | PASS (viabilidade) |
| 1 | `bash -n scripts/ci/latency_probe.sh` + corrida completa | 1ª corrida (crop nativo): reps 3,19/2,76/3,17s; reexecução pós-ACR (head `6951e3f`): reps **2,21/1,97/2,01s** | PASS |
| 2 | Inspeção do screenshot final (`latency-shot.png`) | painel com entradas do mount e badges `REMOTEONLY` pós-flip (OCR do crop: `REMOTEONLY` ×4 na conferência da ACR) | PASS |
| 3 | Primeira versão com OCR full-frame | rep3 mediu 5,40s (falha honesta) — overhead de OCR ~1s/poll identificado; correção: captura já recortada via `import -crop` (sem resize, que degradava a leitura) + cadência 0,25s + flip atômico (tmp+mv) + frame removido antes de cada captura | PASS (medição corrigida, orçamento intacto) |
| 4 | Gates baratos (sintaxe, SDD, secrets) | `bash -n` OK; converge-append-only/sdd-completeness PASS; secrets 643/0 findings | PASS |
| 5 | CI no head do PR (step novo + artefato do screenshot) | run 47619939228 FAIL inicial (runner sem `tesseract` — script falhou alto como desenhado); correção instalou `tesseract-ocr` nos pré-requisitos; run 47620513733 PASS no head `faae46f` (reps CI 2,61/2,00/1,98s), run 47621759891 PASS 6m55s no head `6951e3f` e run 47622413104 PASS 7m41s no head final `b826f83` (merge `2ef40f4` em dev), com artefato `latency-probe-screenshot` presente | PASS |
| ACR | revisão independente em sessão distinta | rodada 1 `correct-with-findings` (zero blockers): médio de margem/flake endereçado com captura recortada na origem (import -crop) + retry único no step da CI; lows corrigidos (frame novo a cada poll via `rm -f`+import com crop, flip atômico tmp+mv, screenshot de falha preservado no cleanup, wording de cadência/STATE); reexecução local pós-correções PASS (1,97–2,21s) | PASS |

Delimitação: o tempo medido inclui o ciclo de polling de 2s do app, a cadência de captura do probe (0,25s + import/OCR do crop) e o render — é um teto honesto para mudança→visualização contra fake instantâneo. O p95 formal do SC-001 (≥3 repetições é atendido aqui como 3 flips; distribuição/VFS real) e a parte overlay seguem `[NV]`.

Fechamento (ciclo 052): PR #268 MERGED como `2ef40f4` em `dev` (head `b826f83`); CI `verify.sh` SUCCESS nos runs 47620513733, 47621759891 e 47622413104. ACR independente em 2 rodadas — veredito final `correct`, zero blockers: reexecução do probe PASS (max 2,61s, OCR confirmando badges `REMOTEONLY`, zero processos órfãos); captura recortada na origem (`import -crop`), flip atômico, frame novo a cada poll e retry único declarado no step endereçam os achados da rodada 1.
