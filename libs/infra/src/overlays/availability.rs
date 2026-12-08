//! Per-manager overlay availability with explicit reasons.
//!
//! [`capability`](super::capability) answers "is a mechanism installed"; this
//! module answers, for every supported file manager, whether it is installed,
//! whether an integration can be installed, and why not when it cannot. All
//! system facts are injected through [`HostProbe`], so the rules are pure and
//! testable; [`HostProbe::from_env`] is the thin, best-effort reader.
//!
//! Availability is about the mechanism, never about a loaded plugin: a host
//! can be `Available` and still fail to load the extension at runtime.

use std::path::PathBuf;

use super::capability::detect_overlay_capabilities;

/// File managers the project knows how to reason about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OverlayHost {
    /// KDE Dolphin (KF6 `KOverlayIconPlugin`).
    Dolphin,
    /// GNOME Files (`InfoProvider` via nautilus-python).
    Nautilus,
    /// Cinnamon Nemo (API 3.0 via nemo-python).
    Nemo,
    /// MATE Caja (via python-caja).
    Caja,
    /// Xfce Thunar (no dynamic emblem API).
    Thunar,
    /// `PCManFM-Qt`, the `LXQt` file manager (no plugin loader).
    PcmanfmQt,
}

impl OverlayHost {
    /// Every supported host, in the assessment's priority order.
    pub const ALL: [Self; 6] = [
        Self::Dolphin,
        Self::Nautilus,
        Self::Nemo,
        Self::Caja,
        Self::Thunar,
        Self::PcmanfmQt,
    ];

    /// Stable identifier used by the IPC payload and the UI.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Dolphin => "dolphin",
            Self::Nautilus => "nautilus",
            Self::Nemo => "nemo",
            Self::Caja => "caja",
            Self::Thunar => "thunar",
            Self::PcmanfmQt => "pcmanfm-qt",
        }
    }

    /// Human-readable manager name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Dolphin => "Dolphin (KDE)",
            Self::Nautilus => "Nautilus (GNOME Files)",
            Self::Nemo => "Nemo (Cinnamon)",
            Self::Caja => "Caja (MATE)",
            Self::Thunar => "Thunar (Xfce)",
            Self::PcmanfmQt => "PCManFM-Qt (LXQt)",
        }
    }

    const fn loader(self) -> Option<&'static str> {
        match self {
            Self::Nautilus => Some("nautilus-python"),
            Self::Nemo => Some("nemo-python"),
            Self::Caja => Some("python-caja"),
            Self::Dolphin | Self::Thunar | Self::PcmanfmQt => None,
        }
    }
}

/// What a host's integration state is, from the mechanism's point of view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayAvailability {
    /// The host is installed and an integration can be installed.
    Available,
    /// The host is installed but its extension loader package is missing.
    NeedsHostPackage,
    /// The host is installed but the session does not load user plugins.
    NeedsConfiguration,
    /// The host runs sandboxed and needs an extension point.
    Sandboxed,
    /// The host has no dynamic emblem mechanism at all.
    NoMechanism,
    /// The host is not installed on this machine.
    NotInstalled,
}

impl OverlayAvailability {
    /// Stable identifier used by the IPC payload.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Available => "available",
            Self::NeedsHostPackage => "needs-host-package",
            Self::NeedsConfiguration => "needs-configuration",
            Self::Sandboxed => "sandboxed",
            Self::NoMechanism => "no-mechanism",
            Self::NotInstalled => "not-installed",
        }
    }
}

/// One host with its availability and an actionable reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverlayHostStatus {
    host: OverlayHost,
    availability: OverlayAvailability,
}

impl OverlayHostStatus {
    /// Borrows the host.
    #[must_use]
    pub const fn host(&self) -> OverlayHost {
        self.host
    }

    /// Copies the availability.
    #[must_use]
    pub const fn availability(&self) -> OverlayAvailability {
        self.availability
    }

    /// Fixed explanation for states that need an action, `None` otherwise.
    #[must_use]
    pub fn reason(&self) -> Option<&'static str> {
        match (self.host, self.availability) {
            (OverlayHost::Dolphin, OverlayAvailability::NeedsConfiguration) => {
                Some("QT_PLUGIN_PATH is not set: Dolphin may not load per-user plugins")
            }
            (OverlayHost::Nautilus, OverlayAvailability::NeedsHostPackage) => {
                Some("install python3-nautilus (nautilus-python)")
            }
            (OverlayHost::Nemo, OverlayAvailability::NeedsHostPackage) => {
                Some("install nemo-python")
            }
            (OverlayHost::Caja, OverlayAvailability::NeedsHostPackage) => {
                Some("install python3-caja (python-caja)")
            }
            (
                OverlayHost::Nautilus | OverlayHost::Nemo | OverlayHost::Caja,
                OverlayAvailability::Sandboxed,
            ) => Some("the file manager runs in Flatpak: an extension point is required"),
            (OverlayHost::Thunar | OverlayHost::PcmanfmQt, OverlayAvailability::NoMechanism) => {
                Some("this file manager has no dynamic emblem API")
            }
            _ => None,
        }
    }
}

/// System facts injected into the availability rules.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HostProbe {
    executables: Vec<String>,
    extension_loaders: Vec<String>,
    qt_plugin_dirs: Vec<PathBuf>,
    qt_plugin_path_set: bool,
    flatpak: bool,
}

impl HostProbe {
    /// Empty probe: nothing installed.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Records an installed executable (binary name in `PATH`).
    #[must_use]
    pub fn with_executable(mut self, name: impl Into<String>) -> Self {
        self.executables.push(name.into());
        self
    }

    /// Records an installed extension loader (e.g. `nautilus-python`).
    #[must_use]
    pub fn with_extension_loader(mut self, name: impl Into<String>) -> Self {
        self.extension_loaders.push(name.into());
        self
    }

    /// Records the Qt plugin directories of the session.
    #[must_use]
    pub fn with_qt_plugin_dirs(mut self, dirs: Vec<PathBuf>) -> Self {
        self.qt_plugin_dirs = dirs;
        self
    }

    /// Records whether `QT_PLUGIN_PATH` is exported.
    #[must_use]
    pub const fn with_qt_plugin_path_set(mut self, set: bool) -> Self {
        self.qt_plugin_path_set = set;
        self
    }

    /// Records whether the file managers run sandboxed.
    #[must_use]
    pub const fn with_flatpak(mut self, flatpak: bool) -> Self {
        self.flatpak = flatpak;
        self
    }

    fn has_executable(&self, name: &str) -> bool {
        self.executables.iter().any(|entry| entry == name)
    }

    fn has_loader(&self, name: &str) -> bool {
        self.extension_loaders.iter().any(|entry| entry == name)
    }

    /// Best-effort probe of this machine: `PATH` scan for the managers,
    /// extension loader directories, Qt plugin dirs and the Flatpak marker.
    /// Heuristics are labelled as such: a missing directory only means "not
    /// found", never "absent".
    #[must_use]
    pub fn from_env() -> Self {
        let mut probe = Self::new();
        for host in OverlayHost::ALL {
            let binary = match host {
                OverlayHost::Dolphin => "dolphin",
                OverlayHost::Nautilus => "nautilus",
                OverlayHost::Nemo => "nemo",
                OverlayHost::Caja => "caja",
                OverlayHost::Thunar => "thunar",
                OverlayHost::PcmanfmQt => "pcmanfm-qt",
            };
            if executable_in_path(binary) {
                probe = probe.with_executable(binary);
            }
        }
        if let Some(home) = std::env::var_os("HOME") {
            let home = PathBuf::from(home);
            for (loader, dir) in [
                ("nautilus-python", home.join(".local/share/nautilus-python")),
                ("nemo-python", home.join(".local/share/nemo-python")),
                ("python-caja", home.join(".local/share/caja-python")),
            ] {
                if dir.is_dir() {
                    probe = probe.with_extension_loader(loader);
                }
            }
            probe = probe.with_flatpak(home.join(".var/app").is_dir());
        }
        probe = probe.with_qt_plugin_dirs(super::capability::qt_plugin_dirs_from_env());
        let qt_plugin_path_set =
            std::env::var_os("QT_PLUGIN_PATH").is_some_and(|value| !value.is_empty());
        probe.with_qt_plugin_path_set(qt_plugin_path_set)
    }
}

fn executable_in_path(binary: &str) -> bool {
    let Some(path) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path).any(|dir| dir.join(binary).is_file())
}

/// Computes availability for every supported host from the probe.
#[must_use]
pub fn probe_overlay_hosts(probe: &HostProbe) -> Vec<OverlayHostStatus> {
    OverlayHost::ALL
        .iter()
        .map(|host| OverlayHostStatus {
            host: *host,
            availability: availability_of(*host, probe),
        })
        .collect()
}

fn availability_of(host: OverlayHost, probe: &HostProbe) -> OverlayAvailability {
    let binary = match host {
        OverlayHost::Dolphin => "dolphin",
        OverlayHost::Nautilus => "nautilus",
        OverlayHost::Nemo => "nemo",
        OverlayHost::Caja => "caja",
        OverlayHost::Thunar => "thunar",
        OverlayHost::PcmanfmQt => "pcmanfm-qt",
    };
    if !probe.has_executable(binary) {
        return OverlayAvailability::NotInstalled;
    }
    match host {
        OverlayHost::Dolphin => {
            if detect_overlay_capabilities(&probe.qt_plugin_dirs).badge {
                OverlayAvailability::Available
            } else if probe.qt_plugin_path_set {
                // The user directory is scanned but nothing is installed yet.
                OverlayAvailability::Available
            } else {
                OverlayAvailability::NeedsConfiguration
            }
        }
        OverlayHost::Thunar | OverlayHost::PcmanfmQt => OverlayAvailability::NoMechanism,
        OverlayHost::Nautilus | OverlayHost::Nemo | OverlayHost::Caja => {
            if probe.flatpak {
                OverlayAvailability::Sandboxed
            } else if host.loader().is_some_and(|loader| probe.has_loader(loader)) {
                OverlayAvailability::Available
            } else {
                OverlayAvailability::NeedsHostPackage
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn status(hosts: &[OverlayHostStatus], host: OverlayHost) -> OverlayAvailability {
        hosts
            .iter()
            .find(|entry| entry.host() == host)
            .map(OverlayHostStatus::availability)
            .expect("every host is reported")
    }

    #[test]
    fn empty_probe_reports_nothing_installed() {
        let hosts = probe_overlay_hosts(&HostProbe::new());
        assert_eq!(hosts.len(), OverlayHost::ALL.len());
        assert!(hosts
            .iter()
            .all(|entry| entry.availability() == OverlayAvailability::NotInstalled));
    }

    #[test]
    fn dolphin_needs_configuration_without_qt_plugin_path() {
        let probe = HostProbe::new().with_executable("dolphin");
        let hosts = probe_overlay_hosts(&probe);
        assert_eq!(
            status(&hosts, OverlayHost::Dolphin),
            OverlayAvailability::NeedsConfiguration
        );
        let reason = hosts[0].reason().unwrap_or_default();
        assert!(reason.contains("QT_PLUGIN_PATH"), "{reason}");
    }

    #[test]
    fn dolphin_is_available_once_the_plugin_is_detected() {
        let temp = tempfile::tempdir().expect("tempdir");
        let plugin_dir = temp.path().join("plugins");
        fs::create_dir_all(plugin_dir.join("kf6/overlayicon")).expect("dirs");
        fs::write(plugin_dir.join("kf6/overlayicon/rcloneoverlay.so"), b"x").expect("plugin");
        let probe = HostProbe::new()
            .with_executable("dolphin")
            .with_qt_plugin_dirs(vec![plugin_dir]);
        let hosts = probe_overlay_hosts(&probe);
        assert_eq!(
            status(&hosts, OverlayHost::Dolphin),
            OverlayAvailability::Available
        );
    }

    #[test]
    fn gnome_family_needs_its_loader_and_is_sandboxed_in_flatpak() {
        let probe = HostProbe::new()
            .with_executable("nautilus")
            .with_executable("nemo")
            .with_executable("caja");
        let hosts = probe_overlay_hosts(&probe);
        assert_eq!(
            status(&hosts, OverlayHost::Nautilus),
            OverlayAvailability::NeedsHostPackage
        );
        let loaded = HostProbe::new()
            .with_executable("nautilus")
            .with_extension_loader("nautilus-python");
        assert_eq!(
            status(&probe_overlay_hosts(&loaded), OverlayHost::Nautilus),
            OverlayAvailability::Available
        );
        let sandboxed = HostProbe::new()
            .with_executable("nautilus")
            .with_extension_loader("nautilus-python")
            .with_flatpak(true);
        assert_eq!(
            status(&probe_overlay_hosts(&sandboxed), OverlayHost::Nautilus),
            OverlayAvailability::Sandboxed
        );
    }

    #[test]
    fn thunar_and_pcmanfm_have_no_mechanism() {
        let probe = HostProbe::new()
            .with_executable("thunar")
            .with_executable("pcmanfm-qt");
        let hosts = probe_overlay_hosts(&probe);
        assert_eq!(
            status(&hosts, OverlayHost::Thunar),
            OverlayAvailability::NoMechanism
        );
        assert_eq!(
            status(&hosts, OverlayHost::PcmanfmQt),
            OverlayAvailability::NoMechanism
        );
    }

    #[test]
    fn identifiers_are_unique_and_stable() {
        let mut ids: Vec<&str> = OverlayHost::ALL.iter().map(|host| host.id()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), OverlayHost::ALL.len());
        assert_eq!(OverlayHost::Dolphin.id(), "dolphin");
        assert_eq!(
            OverlayAvailability::NeedsHostPackage.id(),
            "needs-host-package"
        );
    }
}
