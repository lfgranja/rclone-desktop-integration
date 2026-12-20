# Evidence — interação real (teclado e mouse) na janela Tauri

- **Data**: 2026-12-20
- **Venue**: host local; app Tauri debug + `dist` em sandbox `bwrap` com Xvfb próprio (`:99`), D-Bus privado, `HOME`/`XDG_RUNTIME_DIR`/`/dev/shm` privados; rede do host só para o RC em loopback (`127.0.0.1:5599`, fork pinado com mount FUSE). Nenhuma janela na tela do operador.
- **Injeção de input**: sem `xdotool`/`xte` no host, um injetor mínimo em C (`inject.c`, compilado com `gcc … -lXtst -lX11`, XTest) - sem instalar nada no sistema.

## Comandos `[EV]`

```text
$ gcc -O2 -o /var/tmp/inject /var/tmp/inject.c -lXtst -lX11    # compila
# dentro do sandbox, com o app aberto no painel principal:
$ /opt/inject Tab
$ /opt/inject click 444 381        # filtro "Em voo"
```

## Resultado observado `[EV]`

- **Teclado**: após `Tab`, o anel de foco aparece no topo da rail (`assets/after-tab.png` vs `assets/before.png`) — o evento XTest chegou ao webview e o app tratou o foco.
- **Mouse**: após o clique em "Em voo", o filtro passa a selecionado e a lista mostra o estado vazio (`assets/after-click.png`) — clique real processado pela UI.
- A janela mostra `REMOTEONLY` do daemon real do fork no `before` (`/var/tmp/fork/app-probe2/mnt/panel.txt`).

## Limites

- Display virtual (Xvfb) com GL por software; não é a sessão gráfica real do operador.
- Prova eventos reais X11 entregues à janela; não cobre gestos de trackpad, IME ou aceleração por GPU.
- As negações SELinux do at-spi dentro do sandbox são benignas (bus de a11y não sobe); próximos runs usam `GTK_A11Y=none`.
