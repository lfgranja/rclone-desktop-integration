# Test roadmap — mount-liveness-watchdog (024)

- **Slug**: `mount-liveness-watchdog`
- **Head de código**: a preencher no PR (`feature/024-mount-liveness-watchdog`)
- **Escopo**: watchdog de liveness por mount (detecção, triagem, ações seguras, aviso in-app).
- **Pré-condições**: Linux com FUSE; `rclone` no PATH; app frontend com `node_modules`;
  um mount FUSE real montável (remote de memória ou local).

## Passos

| ID | Superfície | Passo | Esperado | Automação |
|---|---|---|---|---|
| D1 | domínio | `cargo nextest run -p rclone-domain` (classificador + proptest) | zero falso positivo; estados válidos | auto |
| D2 | infra | contrato com servidor fake: timeout/erro/ok/cancelamento | cada caminho mapeado ao estado certo | auto |
| D3 | DTO/Tauri | validação do payload no frontend (vitest) | payload inválido rejeitado | auto |
| D4 | UI | e2e mock: mount saudável vs. sem resposta; triagem; aviso | estados distintos, sem alarme falso | auto |
| D5 | ao vivo | mount FUSE real + `SIGSTOP` no processo do mount | `sem resposta` em ≤ 15 s (SC-001) | semi (lab) |
| D6 | ao vivo | desmontar com fila de uploads pendentes | fila preservada/drenada (spec 015) | semi (lab) |
| D7 | ao vivo | tentar de novo após restart | opções persistidas preservadas (014/017) | semi (lab) |
| D8 | gate | `bash verify.sh` + CI-heavy no head exato | verde | semi |

## Escopo desta entrega (fatia P1)

Executados neste PR: D1 (domínio), D3 (validação do payload) e D5 (probe ao
vivo com mount paralisado); D8 fica no CI remoto do PR. **D2 (contrato do
probe com servidor fake), D4 (e2e mock) e D6/D7 (desmontar/remontar) ficam
para o próximo incremento**, junto com o aviso in-app; a prova da UI contra
mount travado real também fica pendente (`[NV]`).

## Evidência

`.specify/validations/mount-liveness-watchdog/evidence.md` (a preencher), mais o run de CI do PR.

## Rollback

Reverter os commits da branch; nenhum estado de produção ou credencial é tocado.
Mounts do operador não são parados por esta suíte (o lab usa mount próprio em diretório temporário).
