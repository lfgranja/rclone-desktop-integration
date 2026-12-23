# Bug Assessment: deleção recursiva sem preview no navegador de remote

- **Slug**: recursive-delete-preview
- **Verdict**: valid · **Severity**: high (risco de perda de dados)
- **Reported**: 2026-12-23 (achado do ciclo de varredura, não relato de usuário)
- **Environment**: Linux, `dev` = `0620fc7`, rclone upstream 1.76.1, app Tauri

## Symptom

No navegador de remote, apagar um diretório exige dois cliques
("Apagar" → "Confirmar apagar?"), mas a confirmação não mostra o que será
removido. Um diretório com milhares de arquivos apaga com o mesmo gesto de um
arquivo vazio.

## Reproduction

`[EV 2026-12-23]` daemon `rcd` real (backend memória, config temporária):
criar `tree/a.txt` (4 B) e `tree/sub/b.txt` (2 B); `operations/size` em `tree`
→ `{bytes: 6, count: 2}`; `operations/delete` em `tree` → `{}`; listagem
posterior contém apenas o diretório vazio `tree`.

## Expected vs Actual

- **Esperado**: antes do segundo clique, exibir contagem e bytes do alvo; se a
  medição falhar, não apagar.
- **Atual**: o segundo clique apaga a árvore inteira sem indicar o escopo.

## Preserved behavior

- Deleção de arquivo único continua em dois cliques.
- Navegação, criação de pasta, mover e copiar inalterados.
- Nenhum método RC novo: `operations/size` já é exposto por
  `measure_remote_path` (spec 021).

## Root cause

`deleteEntry` arma a operação apenas pela chave (`delete:<path>`); o
`operations/delete` do daemon é recursivo quando o alvo é diretório.

## Proposed Remediation

Medir o alvo com `measure_remote_path` antes de armar; mostrar
`N itens · X` na confirmação; desarmar (fail closed) quando a medição falhar.

## Files likely to change

- `apps/desktop/src/lib/stores/remotes.svelte.ts`
- `apps/desktop/src/lib/components/RemoteManager.svelte`
- `apps/desktop/src/lib/stores/tests/remotes_store.spec.ts`
