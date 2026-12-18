# Contract: close decision (daemon prompt)

## Fluxo

```text
usuário fecha a janela
  └─ Rust: WindowEvent::CloseRequested
       ├─ started_this_session == false? → fecha normalmente
       └─ started_this_session == true?
            ├─ api.prevent_close()
            ├─ emit "daemon-close-question"
            ├─ frontend mostra 1 modal: [Parar agora (default, autofocus)] [Manter até o logout]
            │    (Esc / clique fora = parar; um único diálogo por saída)
            └─ invoke resolve_close_decision({ keepDaemon })
                 ├─ false → para o daemon desta sessão (1 tentativa) → destrói a janela
                 └─ true  → limpa a flag → destrói a janela
  └─ Rust: WindowEvent::Destroyed
       ├─ stop_daemon_started_this_session() (idempotente; no-op se a flag já foi limpa)
       └─ fluxo OAuth ativo? → oauthstop + remoção do parcial, best effort
```

## Regras

- "Manter" promete apenas: continua rodando após fechar o app; **termina no logout** (a unit não é habilitada). A UI diz isso.
- Daemon **adotado** (não iniciado nesta sessão) nunca gera pergunta nem é parado.
- Sem daemon iniciado nesta sessão ⇒ nenhum diálogo.
- Crash/SIGKILL não passam por aqui (limitação registrada; próxima abertura adota).
- Nenhuma preferência é gravada (nem `Preference`, nem `localStorage`).
- Falha ao parar: string fixa secret-free; a janela fecha mesmo assim (uma única tentativa).

## Eventos/comandos

- Evento backend → frontend: `daemon-close-question` (sem payload).
- Comando: `resolve_close_decision({ keepDaemon: boolean }) -> SetupAction { ok, code }` (registrado nos dois modos; `kept` em sucesso de manter, códigos do stop em parar).

## Limites conhecidos

- Focus trap completo no modal não está implementado (autofocus no botão seguro, Esc e clique fora cobrem a dispensa); axe e round-trip na janela real são `[NV]`.
- O cancelamento OAuth no fechamento roda no hook `Destroyed` com orçamento de poll; cada requisição RC tem timeout próprio de 5 s, então o pior caso é limitado pelos timeouts de IO, não por 2 s exatos.
