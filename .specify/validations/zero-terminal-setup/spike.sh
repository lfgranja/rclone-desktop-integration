#!/usr/bin/env bash
# Spike-gate T001 (spec 010): prova executavel do modelo de ownership
# "systemd --user + EnvironmentFile" para o rcd supervisionado pela GUI.
# Uso: bash spike.sh   (host com systemd --user e rclone; usa porta 15573)
set -u
D=$(mktemp -d /tmp/opencode/zt196-spike.XXXXXX)
UNIT=zt196-spike.service
PORT=15573
cleanup() {
  systemctl --user stop "$UNIT" >/dev/null 2>&1 || true
  systemctl --user reset-failed "$UNIT" >/dev/null 2>&1 || true
  rm -rf "$D"
}
trap cleanup EXIT
printf 'RCLONE_RC_ADDR=127.0.0.1:%s\nRCLONE_RC_USER=spike\nRCLONE_RC_PASS=spike-pass-123\n' "$PORT" > "$D/rcd.env"
chmod 600 "$D/rcd.env"
touch "$D/rclone.conf"
BIN=$(command -v rclone) || { echo "FAIL rclone ausente"; exit 1; }
echo "binario: $BIN ($(rclone version | head -1))"

systemd-run --user --unit=zt196-spike --property=EnvironmentFile="$D/rcd.env" --property=WorkingDirectory="$D" "$BIN" rcd --config "$D/rclone.conf" >/dev/null 2>&1 \
  && echo "PASS systemd-run disparou a unit" || echo "FAIL systemd-run nao disparou"
sleep 3
[ "$(systemctl --user is-active "$UNIT" 2>/dev/null)" = active ] && echo "PASS unit active apos start" || echo "FAIL unit nao active"

code=$(curl -s -m 5 -o /dev/null -w "%{http_code}" -u spike:spike-pass-123 -X POST "http://127.0.0.1:$PORT/core/version" -d '{}')
[ "$code" = 200 ] && echo "PASS /core/version autenticado (envfile, sem segredo em argv)" || echo "FAIL version http=$code"
code=$(curl -s -m 5 -o /dev/null -w "%{http_code}" -X POST "http://127.0.0.1:$PORT/core/version" -d '{}')
[ "$code" = 401 ] && echo "PASS sem auth = 401 (listener autenticado)" || echo "FAIL sem-auth http=$code"

code=$(curl -s -m 5 -o /dev/null -w "%{http_code}" -u spike:spike-pass-123 -X POST "http://127.0.0.1:$PORT/vfs/file-status" -d '{"paths":["/tmp"]}')
echo "INFO /vfs/file-status no binario stock: http=$code (404 esperado: endpoint e do fork)"

# Coexistencia: segunda instancia manual na mesma porta deve falhar no bind.
timeout 5 "$BIN" rcd --config "$D/rclone.conf" --rc-addr "127.0.0.1:$PORT" --rc-user spike --rc-pass spike-pass-123 >/dev/null 2>&1
[ $? -ne 0 ] && echo "PASS segunda instancia recusada (bind ocupado)" || echo "FAIL segunda instancia aceitou a porta"

systemctl --user stop "$UNIT" >/dev/null 2>&1
sleep 1
[ "$(systemctl --user is-active "$UNIT" 2>/dev/null)" != active ] && echo "PASS stop encerra a unit" || echo "FAIL unit segue ativa apos stop"
curl -s -m 3 -o /dev/null "http://127.0.0.1:$PORT/core/version" 2>/dev/null \
  && echo "FAIL porta ainda responde apos stop (orfao?)" || echo "PASS porta livre apos stop (sem orfao)"

# Restart pela unit carregada (caminho de produto: unit persistente +
# systemctl start; recriar transient com o mesmo nome colide no manager).
systemctl --user start "$UNIT" >/dev/null 2>&1
sleep 2
[ "$(systemctl --user is-active "$UNIT" 2>/dev/null)" = active ] && echo "PASS restart da unit sobe de novo" || echo "FAIL restart nao subiu"
echo "SPIKE_FIM"
