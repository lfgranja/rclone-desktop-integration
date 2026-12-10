# Evidence — throttle de stat na extensão Python (ciclo 088)

- **Date**: 2026-12-10
- **Branch/worktree**: `feature/088-projection-stat-throttle` / `.specify/queue/worktrees/projection-stat-throttle`
- **Base**: `dev @ 0f5bdfc`
- **Head do PR**: `b0c464f` (gate local executado nesse commit, árvore limpa; este parágrafo de evidência é um delta documental posterior).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `python3 -m unittest discover -s shell_integration/nautilus -p 'test_*.py' -v` | `Ran 18 tests ... OK` | PASS, incluindo a contagem determinística de `os.open` (1; 0 em 50 ms; 1 em 150 ms) e TTL expirando quando o stat não recarrega (arquivo inalterado) |
| 2 | `bash scripts/ci/nemo_overlay_validate.sh` | `NEMO_OVERLAY_VALIDATE: PASS`, `EXIT=0`; `fresh remote=284 ok=337 syncing=282`; expirada `0/0/0`; mesmo arquivo `remote=0 ok=337`; sem extensão `0` | PASS |
| 3 | `bash verify.sh` (raiz) | primeira execução `EXIT=1`: o gate Python exigia `Ran 16 tests` e a suíte tinha 17 (o guard fez o trabalho); `verify.sh` foi para 17 e, depois do teste de relógio regressivo, para **18**; reexecutado no commit `b0c464f`: `EXIT=0`, `verify: PASS`, 54 e2e, `secrets-hygiene: PASS (701)` | PASS |
| 4 | Pasta real com milhares de arquivos no Nemo | — | `[NV]` manual: a contagem de syscalls é provada no teste; a percepção visual fica para o operador |

## Notas

- `STAT_INTERVAL_MS = 100`: a janela é por processo (cache do módulo), não por arquivo; o TTL da projeção continua sendo avaliado em toda chamada, então um snapshot expirado deixa de pintar imediatamente, mesmo dentro da janela de stat.
- Testes existentes que reescrevem a projeção agora avançam o relógio injetado além da janela, refletindo o comportamento real (mudanças em <100 ms aparecem no próximo repaint após a janela).
