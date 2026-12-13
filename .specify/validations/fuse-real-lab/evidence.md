# Evidência — lab FUSE real (venue R$0)

Pré-condições conferidas ao vivo em 2026-12-13T12:09Z: `/dev/fuse` modo 666, `fusermount3 3.18.3`, módulo `fuse` carregado, `rclone v1.75.2` (Fedora 44). O `[NV]` histórico de FUSE vinha de ambientes sem device; neste host o device existe e é acessível sem root.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| Probe manual | `rclone mount <src> <mnt> --daemon --vfs-cache-mode full` em `/tmp/opencode/fuse-lab-148` | `hello.txt` listado e legível no mount (`hello-fuse`) | PASS |
| Probe escrita | Escrita via mount + poll no source | `novo2.txt` apareceu no source após ~6s (write-back default de 5s do VFS), conteúdo idêntico; desmontagem limpa | PASS |
| Script | `bash scripts/ci/fuse_real_lab.sh` (2026-12-13T12:09:58Z; reexecutado após o fix de higiene do trap às 12:14:56Z e após os residuais da ACR r2 às 12:20:07Z, PASS idêntico nas duas) | `read-through-mount: PASS`, `write-back-to-source: PASS`, `unmount-clean: PASS`, `fuse-real-lab: PASS`, EXIT=0 | PASS |
| Resíduos | `mountpoint` no lab manual + `ls` de labs temporários após o script | "not a mountpoint"; nenhum diretório residual | PASS |

**Leitura:** FUSE real funciona neste host a custo R$0 — mount, leitura, escrita com write-back e desmontagem limpa, sem root e sem resíduo. Isso remove a premissa ambiental do `[NV]` de FUSE nos `validate.md` (a evidência restante é exercitar cenários: remote real em nuvem, reconnect FR-018 sobre mount real, permissões).

**Resíduos `[NV]` que esta evidência NÃO cobre:** mount contra remote de nuvem real (credenciais/LAB externo), semântica `--allow-other`/multiusuário, desempenho/latência formal sobre FUSE (existe probe de latência separado), e sessões em outros kernels/hosts.
