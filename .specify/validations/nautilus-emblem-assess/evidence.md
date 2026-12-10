# Evidence — assess emblemas no Nautilus (ciclo 093)

- **Date**: 2026-12-10
- **Branch/worktree**: `feature/093-nautilus-emblem-assess` / `.specify/queue/worktrees/nautilus-emblem-assess`
- **Base**: `dev @ 179249d`

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | Fontes primárias GNOME (nautilus 46.4 `grid-cell.c`/`file.c`, GTK4 docs, spec freedesktop) | Gate `has_gicon` + nomes `emblem-<kw>`/` <kw>` confirmados no código | PASS |
| 2 | Lab estágio A (produto atual) em container | Sonda: `has_icon rclone-remote=True`; screenshot: glifo cinza, 0 px coloridos | PASS (reproduz 090) |
| 3 | Lab todos-os-locais (payload sem guard) | **Emblemas desenhados e vistos** (nuvem/visto/sincronização); 54/62/50 px | PASS |
| 4 | Lab estágio C2 (só PNGs sized do usuário) | **Emblemas desenhados e vistos**; mesmos 54/62/50 px | PASS (suficiente) |
| 5 | `bash verify.sh` (docs-only) | a preencher no PR | a preencher |
