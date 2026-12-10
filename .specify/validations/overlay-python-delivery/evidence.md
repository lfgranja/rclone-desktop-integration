# Evidence — payload Python embutido (ciclo 089)

- **Date**: 2026-12-10
- **Branch/worktree**: `feature/089-embed-overlay-payload` / `.specify/queue/worktrees/embed-overlay-payload`
- **Base**: `dev @ 3f2790f`

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo test -p rclone-infra --lib overlay` | 29 passed | PASS (bytes installer + rejeições) |
| 2 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked --lib` | `22 passed` | PASS (embedded install sem payload dir, override vence, override inválido falha) |
| 3 | crate fmt/clippy | fmt ok; `No issues found` | PASS |
| 4 | `python3 -m unittest discover -s shell_integration/nautilus -p 'test_*.py'` | `Ran 18 tests ... OK` | PASS (extensão inalterada) |
| 5 | `bash scripts/ci/nemo_overlay_validate.sh` | `NEMO_OVERLAY_VALIDATE: PASS`, `EXIT=0`; contagens fresh/expired/swap/noext inalteradas | PASS |
| 6 | `bash verify.sh` (head `dda32b3`) | `EXIT=0`; `verify: PASS`; 54 e2e; `secrets-hygiene: PASS (734)` | PASS |
| 7 | Build sem `shell_integration/nautilus/` (mutação: mover o diretório e `cargo check`) | `error: couldn't read .../rclone-unavailable.svg`; `EXIT=101` | PASS: falha em compile time |

## Validações de computer use (ciclo 089)

- **Pasta grande (10k arquivos), Nemo sob Xvfb, sandbox**: janela pronta em **11.531 ms com a extensão** e **8.881 ms sem a extensão**; sem traceback; a captura não mostrou pixels de emblema nas posições analisadas (os dois arquivos com badge podem estar fora da área renderizada ou a captura ocorreu antes da pintura). Registrado como `[EV]` de tempo de abertura e `[NV]` para a percepção de fluidez/emblema na pasta grande; a contagem de syscalls é provada pelo teste de throttle.
- **Nautilus real**: a tentativa anterior (ciclo 084) não renderizou janela útil sob Xvfb mínimo; nova tentativa fica registrada como `[NV]`/bloqueada pelo ambiente.
- **Caja real**: `python3-caja` (loader) não instalado; runtime `[NV]`.
- **Loader do host ausente**: não simulável sem remover o pacote do sistema; o teste cobre "sem a nossa extensão" (degradação), não "sem o loader".
