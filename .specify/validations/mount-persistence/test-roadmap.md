# Test roadmap: 017 mount-persistence

**Escopo**: perfil de intenção de mounts e reconciliação na abertura (spec 017).
**Pré-condições**: toolchain do repositório; fork pinado em `/var/tmp/fork/...` para a sonda.

## Passos

1. **Domínio**: `cargo nextest run -p rclone-domain --locked` (plano de reconciliação: só desejado ∧ configurado ∧ ausente; órfãos; nunca desmonta; nome mais longo não conta como montado).
2. **Infra**: `cargo nextest run -p rclone-infra --locked` (store do perfil: arquivo ausente, round-trip `0600`, documento inválido rejeitado inteiro).
3. **Ao vivo**: sonda do fork confirma `mount/listmounts`/`mount/mount`; captura real mostra a seção de perfil.
4. **Ponte Tauri**: `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked`.
5. **Frontend**: `check`, `test:unit` (validador + store), `test:e2e -- tests/e2e/remotes.spec.ts`.
6. **Gate completo**: `bash verify.sh` no head exato.

## Superfícies

Domínio (plano), infra (store de arquivo), ponte Tauri (3 comandos), store e painel do frontend.

## Automação

Passos 1–2 e 5 em testes; 3 é sonda registrada; 6 é o gate autoritativo.

## Rollback

Reverter os commits da branch; o perfil é intenção local e nada do rclone é alterado por ela.
