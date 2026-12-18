# Contract: close decision (daemon prompt)

## Fluxo

```text
usuário fecha a janela
  └─ Rust: WindowEvent::CloseRequested
       ├─ fluxo OAuth ativo? → oauthstop + cleanup do parcial (teto curto, best effort)
       ├─ started_this_session == false? → fecha normalmente (hook Destroyed para se preciso)
       └─ started_this_session == true?
            ├─ api.prevent_close()
            ├─ emit "daemon-close-question"
            ├─ frontend mostra 1 modal: [Parar agora (default)] [Manter até o logout]
            └─ invoke resolve_close_decision({ keepDaemon })
                 ├─ false → setup_stop_daemon() (muda só o daemon desta sessão) → fecha
                 └─ true  → limpa a flag, mantém daemon+envfile → fecha
```

## Regras

- Um único diálogo por saída; dispensar (Esc/click fora) = default **parar**.
- "Manter" promete apenas: continua rodando após fechar o app; **termina no logout** (a unit não é habilitada). A UI diz isso.
- Daemon **adotado** (não iniciado nesta sessão) nunca gera pergunta nem é parado.
- Sem daemon iniciado nesta sessão ⇒ nenhum diálogo.
- Crash/SIGKILL não passam por aqui (limitação registrada; próxima abertura adota).
- Nenhuma preferência é gravada (nem `Preference`, nem `localStorage`).
- Falha ao parar no fechamento: string fixa secret-free; o fechamento não é bloqueado.

## Eventos/comandos

- Evento backend → frontend: `daemon-close-question` (sem payload).
- Comando frontend → backend: `resolve_close_decision({ keepDaemon: boolean }) -> { stopped: boolean }` (registrado nos dois modos).
