# Source: rc-bwlimit

Sonda ao fork pinado `[EV]` 2026-12-22 (`rclone rcd --rc-no-auth`, POST JSON).

- Presente em `rc/list`: `core/bwlimit`, "Set the bandwidth limit."
- Parâmetro: só `rate` (string, opcional). Ausente = consulta; presente = aplica. Uma entrada `BANDWIDTH` ou `UP:DOWN`, cada lado `N[.N][K|M|G|T|P]` ou `off`.
- Retorno sempre com `rate`, `bytesPerSecond`, `bytesPerSecondTx`, `bytesPerSecondRx` (`-1` = off).

| `rate` enviado | retornado | Tx | Rx |
|---|---|---|---|
| `{}` | `off` | -1 | -1 |
| `1M` | `1Mi` | 1048576 | 1048576 |
| `1M:2M` | `1Mi:2Mi` | 1048576 | 2097152 |
| `off:1M` | `off:1Mi` | -1 | 1048576 |
| `1M:off` | `1Mi:off` | 1048576 | -1 |
| `0.5M` | `512Ki` | 524288 | 524288 |
| `0` | `off` | -1 | -1 |

- Erros: `banana` → 500 `bad suffix 'a'`; `""` → 500 `empty string`; timetable → 500 `need exactly 1 bandwidth setting`; `123` → 400 tipo.
- Semântica: `UP:DOWN` = Tx:Rx; retorno é lossy (`1M`→`1Mi`) - usar Tx/Rx numéricos. Global do daemon, só em memória.
