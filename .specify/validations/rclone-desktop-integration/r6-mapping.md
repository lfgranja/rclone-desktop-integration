# R6 — mapeamento `T###` → issue (ciclo 002)

**Data:** 2026-11-29 · **Feature:** `specs/001-rclone-desktop-integration/tasks.md` · **Remote:** `lfgranja/rclone-desktop-integration` (GitHub).

**Resultado:** PASS `[EV]` — 39 issues criadas, `#97`–`#135`, uma para cada tarefa `T001`–`T039`. Registro da execução em `.specify/validations/rclone-desktop-integration/evidence.md` A8.

**Comando usado:** loop POSIX em shell executado na raiz do ALVO (não `/speckit.github.taskstoissues` — as ferramentas MCP `issue_write` não estão disponíveis nesta sessão — e não o script Forgejo `sync_tasks_to_forgejo_issues.py`). Antes da criação, foi verificada a ausência de issues `T###` com `gh issue list --state all --limit 1000 --json number,title --jq '.[] | select(.title|test("\\bT[0-9]{3,}\\b")) | "\(.number) \(.title)"'`. Extração e criação:

```sh
sed -n -E 's/^- \[ \] (T[0-9]{3}) (\[P\] )?(\[US[0-9]\] )?(.*)$/\1\t\4/p' specs/001-rclone-desktop-integration/tasks.md > /tmp/rclone-r6-clean.tsv
# para cada linha de /tmp/rclone-r6-clean.tsv (id, desc):
#   short="$id: ${desc:0:230}…"  quando o título ultrapassa 230 caracteres
#   body contém "Tracked from `specs/001-rclone-desktop-integration/tasks.md` (R6, ciclo 002)."
#                e "Full task: $desc"
url=$(gh issue create --repo lfgranja/rclone-desktop-integration --title "$short" --body "$body" 2>/dev/null | tail -1)
printf '%s\t#%s\t%s\n' "$id" "${url##*/}" "$url" >> /tmp/rclone-r6-mapping.tsv
```

**Títulos:** truncados para 230 caracteres porque o GitHub limita o título da issue; o sufixo `…` marca o corte. O texto completo da tarefa está no **corpo** de cada issue (`Full task: $desc`). Os números abaixo são os observados na saída do `gh issue create`, não inferidos.

| Tarefa | Issue | URL |
|---|---|---|
| T001 | #97 | https://github.com/lfgranja/rclone-desktop-integration/issues/97 |
| T002 | #98 | https://github.com/lfgranja/rclone-desktop-integration/issues/98 |
| T003 | #99 | https://github.com/lfgranja/rclone-desktop-integration/issues/99 |
| T004 | #100 | https://github.com/lfgranja/rclone-desktop-integration/issues/100 |
| T005 | #101 | https://github.com/lfgranja/rclone-desktop-integration/issues/101 |
| T006 | #102 | https://github.com/lfgranja/rclone-desktop-integration/issues/102 |
| T008 | #103 | https://github.com/lfgranja/rclone-desktop-integration/issues/103 |
| T010 | #104 | https://github.com/lfgranja/rclone-desktop-integration/issues/104 |
| T007 | #105 | https://github.com/lfgranja/rclone-desktop-integration/issues/105 |
| T009 | #106 | https://github.com/lfgranja/rclone-desktop-integration/issues/106 |
| T011 | #107 | https://github.com/lfgranja/rclone-desktop-integration/issues/107 |
| T012 | #108 | https://github.com/lfgranja/rclone-desktop-integration/issues/108 |
| T013 | #109 | https://github.com/lfgranja/rclone-desktop-integration/issues/109 |
| T014 | #110 | https://github.com/lfgranja/rclone-desktop-integration/issues/110 |
| T015 | #111 | https://github.com/lfgranja/rclone-desktop-integration/issues/111 |
| T016 | #112 | https://github.com/lfgranja/rclone-desktop-integration/issues/112 |
| T017 | #113 | https://github.com/lfgranja/rclone-desktop-integration/issues/113 |
| T018 | #114 | https://github.com/lfgranja/rclone-desktop-integration/issues/114 |
| T019 | #115 | https://github.com/lfgranja/rclone-desktop-integration/issues/115 |
| T020 | #116 | https://github.com/lfgranja/rclone-desktop-integration/issues/116 |
| T021 | #117 | https://github.com/lfgranja/rclone-desktop-integration/issues/117 |
| T022 | #118 | https://github.com/lfgranja/rclone-desktop-integration/issues/118 |
| T023 | #119 | https://github.com/lfgranja/rclone-desktop-integration/issues/119 |
| T024 | #120 | https://github.com/lfgranja/rclone-desktop-integration/issues/120 |
| T025 | #121 | https://github.com/lfgranja/rclone-desktop-integration/issues/121 |
| T026 | #122 | https://github.com/lfgranja/rclone-desktop-integration/issues/122 |
| T027 | #123 | https://github.com/lfgranja/rclone-desktop-integration/issues/123 |
| T028 | #124 | https://github.com/lfgranja/rclone-desktop-integration/issues/124 |
| T031 | #125 | https://github.com/lfgranja/rclone-desktop-integration/issues/125 |
| T029 | #126 | https://github.com/lfgranja/rclone-desktop-integration/issues/126 |
| T030 | #127 | https://github.com/lfgranja/rclone-desktop-integration/issues/127 |
| T032 | #128 | https://github.com/lfgranja/rclone-desktop-integration/issues/128 |
| T033 | #129 | https://github.com/lfgranja/rclone-desktop-integration/issues/129 |
| T034 | #130 | https://github.com/lfgranja/rclone-desktop-integration/issues/130 |
| T035 | #131 | https://github.com/lfgranja/rclone-desktop-integration/issues/131 |
| T036 | #132 | https://github.com/lfgranja/rclone-desktop-integration/issues/132 |
| T037 | #133 | https://github.com/lfgranja/rclone-desktop-integration/issues/133 |
| T038 | #134 | https://github.com/lfgranja/rclone-desktop-integration/issues/134 |
| T039 | #135 | https://github.com/lfgranja/rclone-desktop-integration/issues/135 |

A ordem da tabela reproduz a ordem de criação observada (a extração de `tasks.md` segue a ordem do arquivo, com `T008`/`T010` antes de `T007`/`T009`). A existência das issues **não** equivale a implementação, teste ou aprovação R4: os 16 passos de produto em `evidence.md` permanecem `[NV]`.
