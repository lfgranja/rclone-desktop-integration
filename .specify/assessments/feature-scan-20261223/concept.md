# Idea Concept: opções para o próximo incremento

- **Slug**: feature-scan-20261223
- **Created**: 2026-12-23

## Opções (mínimo 2)

### A. Watchdog de liveness por mount + triagem (M)

Probe fora de banda por mount (stat/readdir de sentinela com timeout,
`vfs/stats` com teto, timestamp do último sucesso), classificação
`responsivo / lento / travado / obsoleto-pós-suspensão`, distinta de "montado",
com restart seguro (unmount → remount) ou unmount forçado confirmado.

- **Prós**: maior severidade restante; `#10352` (uma listagem lenta bloqueia o
  mount), `#10519` (FUSE bloqueia suspend), fórum 53161 (gerenciador congelado).
- **Contras**: risco de probe travar no mesmo mount; precisa de timeout real em
  cada chamada; remount precisa respeitar opções e fila de uploads.

### B. Preview de operação destrutiva (S)

Antes de apagar/purgar, medir o alvo (`operations/size`) e mostrar
`N itens · X`; desarmar se a medição falhar.

- **Prós**: barato, verificável, corrige perda de dados possível hoje.
- **Contras**: só protege o que passa pela UI; não substitui backup.

### C. Notificações in-app acionáveis (S)

Superfície dentro do app (sem tray) para falha de transferência, mount caído,
cache acima do limiar, com uma ação cada.

- **Prós**: multiplica o valor de 013/016; baixo custo.
- **Contras**: sem tray, só vale com o app aberto; pode virar ruído.

### D. Compare/diff read-only entre dois paths (M)

Relatório usando `operations/check`/`hashsum`.

- **Prós**: paridade de apresentação com pares.
- **Contras**: custa hash em árvores grandes; valor menor que A/B/C agora.

## Trade-offs

| Opção | Impacto | Risco | Dependência | Verificação | Score da fila |
|---|---|---|---|---|---|
| A | alto | médio | timeout real, remount | lab com mount travado | 13.3 |
| B | alto | baixo | nenhuma (método já usado) | unit + e2e + daemon real | 37.5 |
| C | médio | baixo | nenhuma | component + e2e | 30 |
| D | médio | médio | hashsum por backend | lab com remote real | 12 |

## Recomendação

1. **B agora**: já foi executado como correção R5 neste ciclo (o preview mede
   antes de armar; falha desarma).
2. **A em seguida**: é a maior severidade; entra por spec própria.
3. **C** pode ser incorporado à spec de A como superfície de notificação se
   couber no escopo.

## Por que não as outras agora

- **D** rende menos que A no 80/20 e depende de hashsum em backends variados.
- **C sozinha** não fecha a severidade de mount travado.
