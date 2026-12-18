# Quickstart: validação manual e automatizada

**Feature**: setup-guidance-and-daemon-lifecycle · **Date**: 2026-12-17

## Pré-requisitos

- rclone no PATH e daemon RC autenticado em loopback (ou use as ações de setup do próprio app).
- Credencial `rclone-rc` (`usuario:senha`, sem newline) sob `RCLONE_CREDENTIAL_ROOT` (default por usuário).
- Node 22 + `npm ci` em `apps/desktop`; Rust 1.100.0.

## Rodar

```bash
npm --prefix apps/desktop run dev            # Vite :5173 (Tauri dev usa devUrl)
# ou mock determinístico:
# abra http://127.0.0.1:5173/?mock=1&setup=1
```

## Matriz manual (cada passo vira linha do evidence.md)

1. **Systemd ausente** (sandbox/container sem `systemctl --user`, ou mock `systemdAvailable=false`): o painel mostra a causa, a ação de subir daemon fica desabilitada e o comando manual aparece copiável.
2. **Parada honesta**: com daemon manual ativo na porta e systemd inacessível, "Parar daemon" NÃO retorna sucesso.
3. **Systemd volta**: reabilitar o user manager e clicar "Verificar de novo" ⇒ ação volta.
4. **OAuth `open_failed`**: sem `xdg-open` no PATH; a URL aparece copiável.
5. **OAuth porta ocupada**: `nc -l 127.0.0.1 53682` (ou equivalente) antes de iniciar; o código `oauth_port_unavailable` aparece com orientação.
6. **OAuth timeout/fechamento**: iniciar fluxo e fechar a janela; nenhum remote parcial, `oauthstatus` stopped.
7. **Daemon manter**: subir daemon, fechar janela ⇒ pergunta; "Manter" ⇒ reabrir e ver adoção; fechar de novo ⇒ sem pergunta; "Parar" ⇒ encerrado.
8. **Daemon adotado**: daemon manual ativo, fechar ⇒ sem pergunta e sem parada.
9. **Acessibilidade**: axe 0 violações no modal e no painel alterado; foco visível; 44px.

## Automatizado

```bash
bash verify.sh                                              # workspace + frontend + e2e
cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked   # crate Tauri
cargo nextest run -p rclone-domain --locked
cargo nextest run -p rclone-infra --locked
npm --prefix apps/desktop run test:unit
npm --prefix apps/desktop run test:e2e -- tests/e2e/first_run_setup.spec.ts tests/e2e/remotes.spec.ts
```

## Evidência

`evidence.md`: tabela `passo → ação/comando → saída observada → PASS/FAIL → captura`, com `[NV]` nomeado onde o ambiente não permitir (ex.: systemd real).

## Rollback

Nada é migrado nem persistido: reverter é voltar o commit/branch; um daemon mantido pode ser parado pelo painel ou `systemctl --user stop rclone-desktop-integration-rcd.service`.
