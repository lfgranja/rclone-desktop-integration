# Evidence — emblemas PNG no Nautilus (ciclo 094)

- **Date**: 2026-12-11
- **Branch/worktree**: `feature/094-nautilus-emblem-pngs` / `.specify/queue/worktrees/nautilus-emblem-implementation`
- **Base**: `dev @ d9bb3a9`
- **Geração dos PNGs**: `rsvg-convert -w <N> -h <N>` por tamanho a partir dos SVGs (comando executado em container `ubuntu:24.04` + `librsvg2-bin`, mesmas versões do experimento C2 do ciclo 093)

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo test -p rclone-infra --lib overlay` | a preencher | a preencher |
| 2 | crate Tauri `cargo test --locked` | a preencher | a preencher |
| 3 | suíte Python da extensão | a preencher | a preencher |
| 4 | lab Nautilus positivo | a preencher | a preencher |
| 5 | labs Nemo/Caja | a preencher | a preencher |
| 6 | `verify.sh` + crate fmt/clippy | a preencher | a preencher |
