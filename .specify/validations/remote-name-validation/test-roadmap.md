# Roteiro de testes — remote-name-validation

## Objetivo
Garantir que `create_remote`, `update_remote` e `remove_remote` rejeitem nomes vazios e path-like (`.`, `..`, separadores `/`/`\`) antes de qualquer validação RC/chamada de bridge, alinhando com `mount_remote`/`unmount_remote`.

## Escopo
- `apps/desktop/src-tauri/src/commands/remotes.rs` (helper `validate_remote_name` + uso nos 5 comandos)
- Testes Tauri: create/remove/update/mount command tests

## Casos
1. Nome vazio/branco rejeitado com `remote name is required` (já coberto; regressão).
2. Nome inválido (`.`, `..`, `../x`, `a/b`, `a\b`) rejeitado com `remote name is invalid` antes de qualquer chamada RC (novo em create/update/remove; já existia em mount/unmount).
3. Nenhuma chamada a `validate()`/`add_remote()`/`update_remote()`/`remove_remote()` ocorre no caso inválido.
4. Comportamento válido existente preservado (trim + encaminhamento).

## Superfície
- CLI/testes determinísticos (`cargo test` no crate Tauri). Sem UI nova.

## Risco
- Baixo: validação adicional mais restritiva; nomes válidos de remote rclone não contêm `/` ou `\`.
