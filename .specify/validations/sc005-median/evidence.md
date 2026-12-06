# Evidence — sc005-median (ciclo 049, 2026-12-06)

Fonte: logs públicos dos runs `verify.sh` (step `clean_install_probe`) no GitHub Actions, extraídos com `gh run view <id> --log | grep clean_install_probe`. Cada run instala o `.deb` release recém-construído num container Ubuntu 24.04 descartável e mede instalação→primeiro render sem qualquer intervenção.

| Run (verify.sh) | Head | install_seconds | total_seconds |
|---|---|---:|---:|
| 47590670867 | `ebb80a3` (PR #253) | 130 | 136 |
| 47594577799 | `6e1fb1c` (PR #253 v2) | 41 | 47 |
| 47595780236 | `984946b` (PR #254) | 50 | 56 |
| 47597783244 | `7d9338f` (PR #256) | 45 | 51 |
| 47599295350 | `404b0bb` (PR #256 v2) | 89 | 95 |
| 47600156445 | `3e60a5b` (PR #257) | 50 | 57 |
| 47600970289 | `070f9bd` (PR #258) | 62 | 68 |
| 47600955095 | `070f9bd` (push dev) | 41 | 47 |

Cálculo (totais ordenados): 47, 47, 51, 56, 57, 68, 95, 136 → mediana (n=8) = (56+57)/2 = **56,5s**; máximo 136s; 8/8 concluídas sem intervenção (o probe é autônomo por construção). Critério formal SC-005: mediana de 5 instalações limpas **por plataforma** ≤600s com ≥90% sem intervenção — perna Ubuntu 24.04 atendida; demais plataformas seguem `[NV]`. Amostras locais fora desta mediana (ambiente de trabalho distinto): 173s (ACR), 271s/277s, 385s/393s (ciclos 047).

Transparência (apontado pela ACR): o probe evoluiu após a 1ª amostra (`6e1fb1c` adiciona `tesseract`/OCR antes de T2 e `timeout 480` no apt) — fronteiras de tempo, imagem e container inalterados; o OCR pós-render só infla os totais das amostras 2–8 (conservador). Excluindo a 1ª amostra, a mediana é 56s (n=7) — conclusão inalterada. Corroboração fora do n=8 reivindicado: o run do próprio PR (#259, 47602503949) registrou total=44s.

Fechamento (ciclo 049): PR #259 MERGED como `beaefb2` em `dev` (head `2c0325f`); CI `verify.sh` SUCCESS nos runs 47602503949 e 47603449318 (9m14s). ACR independente em 2 rodadas — veredito final `correct`, zero blockers: reextraiu as 8 amostras dos logs, recomputou a mediana (56,5s) e confirmou head `984946b` e a nota de transparência acima.
