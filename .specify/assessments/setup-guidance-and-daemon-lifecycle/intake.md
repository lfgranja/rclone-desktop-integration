# Idea Intake: condução guiada do setup e ciclo de vida do daemon no rcloneDI

- **Slug**: setup-guidance-and-daemon-lifecycle
- **Created**: 2026-12-17
- **Source**: mensagem do operador nesta sessão (diretivas em bracket anexadas a 4 linhas citadas da resposta anterior) + prompt de ciclo completo de assess v1.3 colado
- **Type**: enhancement

## Degradação declarada (arquivos remetidos ausentes)

- `PROMPT_INTAKE.md` e `PROMPT_ORQUESTRACAO_80_20.md` (v5) estão **ausentes neste repo** (confirmado por `ls` em 2026-12-17; mesma degradação dos ciclos `first-run-setup-ui` e `zero-terminal-setup-ui`). Aplicado o fallback mínimo do prompt do ciclo + templates locais `.omp/commands/speckit.assess.*`. Ficou de fora o detalhe remetido: ramos/escadas do intake e hierarquia/proibições/spawn da v5 além dos resumos do prompt do ciclo.
- **Retomada**: não existe nada deste slug no disco; `zero-terminal-setup-ui` (assess concluído em 2026-12-15, virou a spec 010) é **contexto citado**, não retomada. Nenhuma fonte foi re-executada.
- Path-safety: `.specify/` e `.specify/assessments/` são diretórios reais, não symlinks (`readlink -f` verificado antes de escrever).

## Três vozes

### Voz `operador`

- Anexa diretivas em bracket a linhas citadas da resposta anterior, linha a linha:
  - sobre "criar remotes de provedores OAuth ... tranche 2" e sobre "sem `systemd --user`: a ação de daemon falha com mensagem nomeada e o caminho manual continua sendo a saída": **"[Orientar / Guiar a configuração corretamente ao invés de falhar e sair]"**;
  - sobre "daemon manual já na porta ... falha de autenticação" e sobre "o daemon subido pela UI não persiste depois de fechado o app nem após logout": **"[Perguntar se deseja persistir ao fechar ou não]"**.
- Manda rodar este prompt de ciclo completo e parar no `decide` ("orchestrate and ultrathink").
- Exige decisão ao fim: `needs-clarification` não é desfecho; o ciclo termina em `go`, `defer` com gatilho, ou `kill` tipado, por regra escrita.

### Voz `fonte`

> [Orientar / Guiar a configuração corretamente ao invés de falhar e sair]
> [Perguntar se deseja persistir ao fechar ou não]

### Voz `captura`

> - Criar remotes de provedores OAuth sem terminal/colar segredo é a tranche 2 (wizard OAuth), ainda não entregue. Remotes simples ainda podem ser criados pelo formulário do gerenciador de remotes do app.
> - Sem systemd --user: a ação de daemon falha com mensagem nomeada e o caminho manual continua sendo a saída.
> - Daemon manual já na porta: se a credencial local for válida ele é adotado; se divergir, aparece falha de autenticação (não há sondagem nem retry silencioso em outra porta).
> - O daemon subido pela UI não persiste depois de fechado o app nem após logout (a unit não é habilitada) — é por design.

## Restated

Pede-se que, quando o setup do rcloneDI encontra um beco sem saída (criação de remote OAuth pendente, `systemd --user` indisponível), o produto conduza a pessoa à configuração correta dentro da própria UI em vez de apenas falhar com mensagem e encerrar a ajuda; e que, ao fechar, o daemon subido pela UI respeite uma escolha explícita de persistir ou não, em vez de sempre parar.

## Origin & Context

- **Raised by**: operador/SWE nesta sessão
- **Trigger**: pós-spec 010 (setup zero-terminal shipped): os três becos restantes apareceram na conversa sobre instalação no Fedora e são diretivas diretas do operador sobre o comportamento shipped.
- **Capturado em**: 2026-12-17

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-1 — o que "guiar" significa em cada caso: instruções nomeadas na tela com comandos copiáveis, ações executáveis pela UI, ou wizard completo? E qual o limite aceitável quando `systemd --user` não existe, dado que spawn alternativo exige prova (spec 010, Edge Cases)? Destino único: research.md/eixo `systemd-ausente`.]
- [NEEDS CLARIFICATION: NC-2 — semântica da persistência do daemon: perguntar sempre ao fechar, lembrar a escolha, qual default? Persistir só após fechar o app ou também após logout (habilitar a unit)? Destino único: research.md/eixo `persistencia-daemon`.]
- [NEEDS CLARIFICATION: NC-3 — o escopo do wizard OAuth (tranche 2 da spec 010, FR-007) é retomado integralmente ou só a parte de "não falhar e sair" (estados de erro, cancelamento, porta ocupada)? Destino único: research.md/eixo `oauth-guiado`.]
