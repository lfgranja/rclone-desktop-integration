# Roteiro — prova ponta a ponta do deb (ciclo 096)

| # | Passo | Esperado | Automatizável |
|---|---|---|---|
| 1 | Baixar `deb-bundle` da CI do head atual (`dev @ c5a2417`) e conferir versão/embedded | deb `0.0.3-alpha` com `InfoProvider` no binário | sim |
| 2 | `DEB_PATH=<deb da CI> bash scripts/ci/deb_overlay_probe.sh` (probe estendido com etapa Nautilus) | clique Ativar → 57 arquivos exatos; Nemo e Nautilus pintam (inspeção visual) | sim (lab) |
| 3 | `bash verify.sh` (script alterado entra no scan) | PASS | sim |
