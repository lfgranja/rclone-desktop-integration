# Evidence — payload Python embutido (ciclo 089)

- **Date**: 2026-12-10
- **Branch/worktree**: `feature/089-embed-overlay-payload` / `.specify/queue/worktrees/embed-overlay-payload`
- **Base**: `dev @ 3f2790f`

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo test -p rclone-infra --lib overlay` | 29 passed | PASS (bytes installer + rejeições) |
| 2 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked --lib` | a preencher | a preencher |
| 3 | crate fmt/clippy | a preencher | a preencher |
| 4 | Python suite | a preencher | a preencher |
| 5 | Nemo lab validator | a preencher | a preencher |
| 6 | `bash verify.sh` | a preencher | a preencher |
| 7 | Build sem `shell_integration/nautilus/` | a preencher | a preencher |

## Validações de computer use (ciclo 089)

- **Pasta grande (10k arquivos), Nemo sob Xvfb, sandbox**: janela pronta em **11.531 ms com a extensão** e **8.881 ms sem a extensão**; sem traceback; a captura não mostrou pixels de emblema nas posições analisadas (os dois arquivos com badge podem estar fora da área renderizada ou a captura ocorreu antes da pintura). Registrado como `[EV]` de tempo de abertura e `[NV]` para a percepção de fluidez/emblema na pasta grande; a contagem de syscalls é provada pelo teste de throttle.
- **Nautilus real**: a tentativa anterior (ciclo 084) não renderizou janela útil sob Xvfb mínimo; nova tentativa fica registrada como `[NV]`/bloqueada pelo ambiente.
- **Caja real**: `python3-caja` (loader) não instalado; runtime `[NV]`.
- **Loader do host ausente**: não simulável sem remover o pacote do sistema; o teste cobre "sem a nossa extensão" (degradação), não "sem o loader".
