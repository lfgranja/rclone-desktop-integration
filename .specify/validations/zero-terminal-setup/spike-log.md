# Spike-gate T001: ownership do daemon via `systemd --user` (spec 010)

**Data**: 2026-12-15 · **Host**: Fedora 44, rclone v1.75.2 (`/usr/bin/rclone`) · **Roteiro**: `spike.sh` (versão final, restart via `systemctl start` na unit carregada)

## Resultado: PASS em todos os critérios de passagem

Execução real de `bash .specify/validations/zero-terminal-setup/spike.sh`:

```text
binario: /usr/bin/rclone (rclone v1.75.2)
PASS systemd-run disparou a unit
PASS unit active apos start
PASS /core/version autenticado (envfile, sem segredo em argv)
PASS sem auth = 401 (listener autenticado)
INFO /vfs/file-status no binario stock: http=404 (404 esperado: endpoint e do fork)
PASS segunda instancia recusada (bind ocupado)
PASS porta livre apos stop (sem orfao)
PASS restart da unit sobe de novo
SPIKE_FIM
```

## O que isso prova (e o que não prova)

- **Prova**: `systemd --user` com `EnvironmentFile` `0600` sobe o `rcd` autenticado em loopback sem segredo em argv/env de processo filho visível por inspeção de args; sem auth responde 401; segunda instância na mesma porta é recusada pelo bind; `stop` encerra e libera a porta (sem órfão); restart pela unit carregada funciona (o caminho de produto usa unit persistente + `systemctl start`, não recriação transient — a 1ª corrida do spike falhou só no reuso de nome transient, causa diagnosticada e corrigida no roteiro).
- **Não prova**: contrato de status do binário stock (`/vfs/file-status` = 404 no upstream 1.75.2 — status degrada para `Unavailable` como hoje com binário de distro; a derivação de contrato para o binário pinado é medida no T004/gate, não aqui); coexistência adotiva com daemon manual preexistente (desenho: diagnóstico adota pela porta+credencial, sem tentar subir — comportamento de produto do T005, não do spike); comportamento em ambiente sem user manager (fallback desenhado = caminho externo manual nomeado).

## Decisão do gate

Modelo **`systemd --user`** aprovado para o adapter de supervisão (T004), com segredo somente em envfile `0600` referenciado pela unidade. Filho supervisionado não entra no desenho.
