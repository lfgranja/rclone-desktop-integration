# Test Roadmap: readme-rewrite (008)

**Spec**: `specs/008-readme-rewrite` (FR-001…FR-010, SC-001…SC-005) · **Tipo**: GOVERNANÇA/documentação (docs-only)
**Superfície**: `README.md` (texto renderizado no GitHub) — sem UI do app, sem captura de tela (`N/A — sem superfície de usuário do produto`; o artefato é prosa).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | grep de padrões proibidos no `README.md` (instrução legada, caminhos inseguros de RC, `[WIP]`, claims de sync/offload como capacidade, superlativos como claim) | 0 ocorrências como instrução/claim; ocorrências apenas em contexto de negação/proibição nomeado no evidence | sim |
| 2 | Resolver todos os links relativos `](…)` do README contra o repo | 100% resolvem para caminho existente | sim |
| 3 | Conferir cadeia obrigatória de subida (`main.rs:33-56`) item a item no texto | `RCLONE_CREDENTIAL_ROOT` obrigatória, endpoint loopback autenticado e defaults presentes | sim (grep) + leitura |
| 4 | Checklist D1–D11 do research contra o texto final | zero divergências materiais | leitura |
| 5 | Fronteira `[NV]` (união WT∪HEAD): nenhuma capacidade `[NV]` como verificada | 0 promoções | leitura + grep |
| 6 | Scan anti-segredo do arquivo final | 0 valores com formato de segredo | sim |
| 7 | `bash scripts/ci/docs_gates.sh` na worktree | PASS | sim |
| 8 | Tamanho do arquivo vs. truncamento GitHub (500 KiB) | bem abaixo | sim |

**Rollback**: reverter o commit do `README.md` (e dos artefatos da spec, se necessário) — nenhum dado, binário ou release é afetado; os assets publicados não mudam.
