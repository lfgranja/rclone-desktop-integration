# Evidence — prova ponta a ponta do deb (ciclo 096)

- **Date**: 2026-12-11
- **Branch/worktree**: `feature/096-deb-e2e-proof` / `.specify/queue/worktrees/deb-e2e-proof`
- **Base**: `dev @ c5a2417` (deb da CI desse head via artifact `deb-bundle`)
- **Head do PR**: árvore com probe estendido + esta evidência (gate local completo nessa árvore; CI do head no PR)

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | Artifact `deb-bundle` do run 48762692990 (CI `dev @ c5a2417`) + `dpkg-deb -f`/`grep` no binário | `Version: 0.0.3-alpha`; `InfoProvider` presente; chave PNG embutida presente | PASS |
| 2 | `DEB_PATH=<deb da CI> bash scripts/ci/deb_overlay_probe.sh` (probe estendido) | PASS 2026-12-11T10:51:43Z: clique Ativar → 57 arquivos exatos; Nemo 284/337/282; Nautilus 54/62/50 com captura inspecionada visualmente (três emblemas desenhados a partir dos arquivos instalados pelo binário real) | PASS |
| 3 | `bash verify.sh` na árvore do worktree | `verify: PASS EXIT=0` (54 e2e; secrets 738/0) | PASS |
- **Nota de execução**: a 1ª corrida do probe estendido falhou no timeout interno de apt (600 s, antes do aumento para 900 s + `--no-install-recommends`); rerun verde com TOTAL_SECONDS=303 no inner. Deb sob teste: 3.508.885 B (artifact `deb-bundle` do run 48762692990).
- **Capturas anexadas** (mesma corrida do PASS): `nemo.png`/`nautilus.png` (telas completas 1920×1400) e recortes ampliados `nemo-crop.png`/`nautilus-crop.png` neste diretório — emblemas visíveis nos três arquivos de teste nos dois gerenciadores.
