# Sources — eixo: persistência de mounts

- **Pergunta decisória**: que evidência separa `go` de `defer/kill` para remontar mounts salvos entre reinícios/login?
- **Executado por**: subagente de pesquisa (evidência apenas; síntese no research.md), 2026-12-20.
- **Selos**: `[EV]` = docs/código citados; `[NV]` = não confirmado.

## Resposta decisiva (curta)

A evidência que separa `go` de `defer/kill` **não** é "o mount sobrevive ao reinício?" — ele não sobrevive. É **"quem é o ator persistente?"**:
- A API RC não tem mount persistente: `mount/mount` via RC **rejeita a opção `daemon`** ("daemon option not supported over the API") e guarda os mounts num mapa **em memória do processo** (`liveMounts`) [S3][S2].
- "Persistir mount" é sempre **reconstruir**: perfil salvo + algo que chame `mount/mount` de novo no login + limpeza do FUSE morto [S3][S4][INF].
- `go` só se o produto aceitar ser esse ator (autostart do app e/ou unit no login) e resolver stale mount e mount root; se o dono natural for systemd/rclone CLI, o app responde `defer/kill`.
- O app já tem metade (daemon supervisionado, start/stop, adoção por porta, mount/unmount/listmounts) e não tem a outra (perfil persistido, autostart, reconciliação, limpeza).

## (1) Padrões da comunidade

systemd user service (mais recomendado; `WantedBy=default.target`, `ExecStop=fusermount3 -u`, morre no logout sem linger) [S12][S13][S11][S7] · systemd system service (`After=network-online.target`, `AssertPathIsDirectory=`) [S9] · fstab/mount helper (`x-systemd.automount`, `_netdev`, config/cache-dir absolutos) [S1][S10] · XDG autostart `.desktop` com `--daemon` [S8][S13] · `rclone mount --daemon` (pai espera o mount, parada manual) [S1] · `Type=notify` (sd_notify; units dependentes esperam) [S1][S6] · linger (`loginctl enable-linger`) [S7].
Guias usam foreground + `Type=notify` [S1][S6]; `--daemon` aparece em `.desktop` [S13]; aviso de PATH/HOME vale para mount units [S1]; ambiente exato do user service `[NV]`.

## (2) O app já tem × faltaria `[EV]` (repo)

**Já tem**: unit de usuário gerada pela GUI para `rclone rcd` (`daemon.rs`; `EnvironmentFile` 0600, `Restart=on-failure`, `After=network.target`, iniciada com `systemctl --user start`, **nunca `enable`**; teste fixa); start espera `is-active`; stop idempotente e apaga o env file; ações de setup; adoção por porta; pergunta de fechamento "manter até logout" vs "parar" (não persistida); mount/unmount/listmounts; projeção de ciclo de vida; persistência de sessão de fato ao "manter" o daemon (adota pela porta ao reabrir); nada de PolicyKit/pkexec/udisks/fusermount no produto; sem tray; `localStorage` só tema + dispensa (ADR 0008).

**Faltaria**: (1) perfil de "mounts desejados"; (2) autostart do app **ou** `enable`/linger da unit (hoje proibido por FR-004/FR-006); (3) reconciliação no início + limpeza de stale mount (`fusermount -uz`); (4) mount root gravável (default `/mnt/rclone`; neste host `/mnt` é root:root 0755 e `/mnt/rclone` não existe `[EV host]`); (5) ADR para o artefato persistido.

## (3) Onde persistir (ADR 0008) `[EV]`

Perfil de mounts **não é preferência de apresentação**: não pode ir para `localStorage` (item 1); se virar chave de `Preference`, dispara o item 4 (fiar o `FileStateStore` em ciclo próprio). Alternativa coerente: arquivo próprio 0600 em diretório 0700 em `~/.config/rclone-desktop-integration/` (mesmo root da credencial/rcd.env via `SecureFileCreator`/`PathValidator`) — mas é artefato novo ⇒ ADR nova ou emenda à 0008. **Nunca**: `rclone.conf`, `XDG_RUNTIME_DIR`, unit systemd como banco sem reconciliação. Se a rota for nativa systemd, as units são a persistência e o app só reconcilia/exibe.

## (4) Órfão e ordem

Mounts RC vivem no `liveMounts` do processo `rcd`; crash ⇒ FUSE em `ENOTCONN` e some do `listmounts` novo → `fusermount -uz` antes de remontar [S3][S4][S5] (alta [INF], `[NV]` no app). Parada limpa desmonta (`atexit` em SIGINT/SIGTERM) [S4][S5]; crash não. Ordem: mount após rcd e rede; app espera a porta (já adota) [S1][S6][S9]. A porta adotada pode ser outro `rcd` (dono dos mounts). Mount fora do RC não aparece e `mount/unmount` responde "mount not found" [S2][S3]. `/mnt/rclone` exige root; `--allow-other` exige fuse.conf [S9]. Reconciliação agressiva pode desmontar com write-back pendente → perda de dados. Duas fontes de verdade (perfil × real).

## (5) Opções

1. Perfil + reconciliar na abertura (sem autostart) · 2. 1 + autostart do app no login + `systemctl --user start` · 3. `enable`/linger da unit + reconciliador (emenda FR-004/FR-006) · 4. Mounts nativos systemd/fstab por mount (fora do modelo RC) · 5. Defer/kill.
Discriminador: aceitar que o app (ou uma unit sua) é o ator persistente. A 2 persiste entre logins sem rever FR-004; a 3 exige emenda; a 4 duplica autoridade.

## (6) Riscos `[EV]`

Stale mount (novo spawn `fusermount -uz` = nova superfície de segurança); mount root não gravável; corrida de ordem; perda de dados no unmount automático; anti-meta (broker/projeção vivem com o app; sem tray, persistir o mount sem o app entrega metade); segredos (perfis 0600 sem credencial); governança (unit `enable` contraria specs; artefato novo exige ADR); `[NV]` systemd real no ambiente do operador, mount FUSE real e janela Tauri real.

## (7) Fontes (acesso 2026-12-20; data `[NV]` quando não impressa)

S1 rclone mount · https://rclone.org/commands/rclone_mount/ · S2 rclone RC · https://rclone.org/rc/ · S3 `cmd/mountlib/rc.go` · https://raw.githubusercontent.com/rclone/rclone/master/cmd/mountlib/rc.go · S4 `cmd/mountlib/mount.go` · https://raw.githubusercontent.com/rclone/rclone/master/cmd/mountlib/mount.go · S5 `lib/atexit/atexit.go` · https://raw.githubusercontent.com/rclone/rclone/master/lib/atexit/atexit.go · S6 systemd.service(5) · https://www.freedesktop.org/software/systemd/man/latest/systemd.service.html · S7 loginctl(1) · https://www.freedesktop.org/software/systemd/man/latest/loginctl.html · S8 Autostart Spec v0.5 · https://specifications.freedesktop.org/autostart-spec/0.5/ (texto via https://gitlab.freedesktop.org/xdg/xdg-specs/-/raw/master/autostart/autostart-spec.xml) · S9 fórum "How to mount Rclone persistently on Fedora Linux (on boot)" · https://forum.rclone.org/t/how-to-mount-rclone-persistently-on-fedora-linux-on-boot/53738 (2026-05-02) · S10 fórum "Mount how to start automatically at boot" · https://forum.rclone.org/t/mount-how-to-start-automatically-at-boot/50424 (mar/2025) · S11 fórum "Rclone mount w/ systemd when user logs in, unmounts @ logout" · https://forum.rclone.org/t/rclone-mount-w-systemd-when-user-logs-in-unmounts-logout/15101 · S12 https://pavelguzenfeld.com/posts/rclone-google-drive-systemd-mount · S13 https://ai.sulat.com/setting-up-an-rclone-mount-as-a-systemd-user-service-49fcb0f2bd8f · stale mount: https://sekin.in/fix-transport-endpoint-is-not-connected-on-linux e https://www.cloudspress.com/fix-transport-endpoint-is-not-connected-on-linux
