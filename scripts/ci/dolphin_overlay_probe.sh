#!/bin/sh
# Dolphin overlay packaging probe (ADR 0005 spike gates 1-2).
#
# Diagnostic only: reports whether THIS machine can build and load a
# per-user KOverlayIconPlugin. It never installs anything, never needs
# root, and always distinguishes [EV] observations from [NV] gaps:
#   exit 0  Dolphin present; report printed (dev headers may still be [NV])
#   exit 1  Dolphin itself is missing
set -u

fail=0

if command -v dolphin >/dev/null 2>&1; then
    echo "dolphin: $(dolphin --version 2>/dev/null | head -1)"
else
    echo "dolphin: MISSING (probe cannot assess packaging)"
    fail=1
fi

plugin_dir=""
if command -v qtpaths6 >/dev/null 2>&1; then
    plugin_dir=$(qtpaths6 --plugin-dir 2>/dev/null)
    echo "qt6 plugin-dir: $plugin_dir"
    overlay_dir="$plugin_dir/kf6/overlayicon"
    if [ -d "$overlay_dir" ]; then
        echo "system overlayicon plugins (coexistence baseline):"
        ls "$overlay_dir"
    else
        echo "system overlayicon dir: absent ($overlay_dir)"
    fi
else
    echo "qtpaths6: MISSING"
fi

echo "QT_PLUGIN_PATH: ${QT_PLUGIN_PATH:-<unset>}"
for user_dir in "$HOME/.local/share/qt6/plugins/kf6/overlayicon" "$HOME/.local/share/kio"; do
    if [ -d "$user_dir" ]; then
        echo "user plugin dir present: $user_dir"
        ls "$user_dir"
    else
        echo "user plugin dir absent: $user_dir"
    fi
done

dev_found=0
for cmake_root in /usr/lib64/cmake /usr/lib/x86_64-linux-gnu/cmake /usr/share/cmake /usr/lib/cmake; do
    if [ -d "$cmake_root" ]; then
        for module in Qt6Config.cmake KIOConfig.cmake KF6Config.cmake; do
            if find "$cmake_root" -name "$module" -print -quit 2>/dev/null | grep -q .; then
                echo "dev module present: $module under $cmake_root"
                dev_found=1
            fi
        done
    fi
done
if [ "$dev_found" -eq 0 ]; then
    echo "dev headers: [NV] Qt6/KF6 development modules not found on this machine;"
    echo "  building the C++ plugin here needs the distro -devel packages"
    echo "  (Fedora: qt6-qtbase-devel kf6-kio-devel) or an extracted local prefix"
    echo "  (see shell_integration/dolphin/README.md for the rootless workflow)."
    echo "DOLPHIN_PROBE: packaging=[NV] dev-headers=absent coexistence-baseline=see-above"
else
    echo "DOLPHIN_PROBE: packaging=dev-headers-present (per-user load still requires the spike)"
fi

exit "$fail"
