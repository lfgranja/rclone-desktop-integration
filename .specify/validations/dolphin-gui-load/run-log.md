== build (plugin + probe) from /home/luis/development/MDMV/projetos/rclone-desktop-integration
PASS build
== fresh projection mapping (incl. outside-root path)
PASS /tmp/rclone-dolphin-validate.ToDwqs/demo/a-local.txt -> [rclone-ok] (expected [rclone-ok])
PASS /tmp/rclone-dolphin-validate.ToDwqs/demo/b-syncing.txt -> [rclone-syncing] (expected [rclone-syncing])
PASS /tmp/rclone-dolphin-validate.ToDwqs/demo/c-error.txt -> [rclone-error] (expected [rclone-error])
PASS /tmp/rclone-dolphin-validate.ToDwqs/demo/e-no-badge.txt -> [] (expected [])
PASS /tmp/rclone-dolphin-validate.ToDwqs/demo/subdir/d-remote.txt -> [rclone-remote] (expected [rclone-remote])
PASS /tmp/rclone-dolphin-validate.ToDwqs/outside.txt -> [] (expected [])
PROBE: PASS (0 failures)
== expired projection paints nothing (entries still present)
PASS /tmp/rclone-dolphin-validate.ToDwqs/demo/a-local.txt -> [] (expected [])
PASS /tmp/rclone-dolphin-validate.ToDwqs/demo/b-syncing.txt -> [] (expected [])
PASS /tmp/rclone-dolphin-validate.ToDwqs/demo/c-error.txt -> [] (expected [])
PASS /tmp/rclone-dolphin-validate.ToDwqs/demo/e-no-badge.txt -> [] (expected [])
PASS /tmp/rclone-dolphin-validate.ToDwqs/demo/subdir/d-remote.txt -> [] (expected [])
PASS /tmp/rclone-dolphin-validate.ToDwqs/outside.txt -> [] (expected [])
PROBE (expired): PASS (0 failures)
== constant-time benchmark (4 vs 10k entries)
PASS median 0.63 us/call (4 entries) vs 0.69 us/call (10k entries)
gui control diff: 0 | expired diff: 487.661
PASS Dolphin paints badges and clears them on expiry
DOLPHIN_VALIDATE: PASS
