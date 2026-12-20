# Evidence — interação real (teclado e mouse) na janela Tauri

- **Data**: 2026-12-20
- **App**: binário debug do Tauri e `dist` construídos de `a8ec929` e `a1418a9` (ambos ancestrais de `dev`; o conteúdo desktop é o de `dev`).
- **Venue**: host local; app em sandbox `bwrap` com Xvfb próprio (`:99`), D-Bus privado, `HOME`/`XDG_RUNTIME_DIR`/`/dev/shm` privados; rede do host só para o RC em loopback (`127.0.0.1:5599`, fork pinado com mount FUSE). Nenhuma janela na tela do operador.
- **Injeção de input**: sem `xdotool`/`xte` no host, um injetor mínimo em C (`inject.c` versionado neste diretório, compilado com `gcc … -lXtst -lX11`, XTest) — nada instalado no sistema.

## Comandos `[EV]`

```text
$ gcc -O2 -o inject inject.c -lXtst -lX11
# dentro do sandbox, com o app aberto no painel principal:
$ ./inject Tab          ; import -window root after-tab.png
$ ./inject click 444 381; import -window root after-click.png
```

## Resultado observado `[EV]`

- **Teclado**: o `Tab` foca o skip link "Pular para os arquivos" (primeiro elemento do tab order), com anel de foco visível (`assets/after-tab.png`, capturado antes de qualquer clique).
- **Mouse**: o clique no chip "Em voo" o seleciona e a lista mostra o estado vazio (`assets/after-click.png`).
- A janela mostra `REMOTEONLY` do daemon real do fork no `before` (`/var/tmp/fork/app-probe2/mnt/panel.txt`).

## Limites

- Display virtual (Xvfb) com GL por software; não é a sessão gráfica real do operador.
- Prova eventos X11 reais entregues à janela; não cobre gestos de trackpad, IME, aceleração por GPU nem leitor de tela.
- As negações SELinux do at-spi dentro do sandbox são benignas (bus de a11y não sobe); próximos runs usam `GTK_A11Y=none`.
