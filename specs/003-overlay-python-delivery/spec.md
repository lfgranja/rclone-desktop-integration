# Feature Specification: Embedded Python overlay payload

**Feature Branch**: `feature/089-embed-overlay-payload`

**Created**: 2026-12-10

**Status**: Draft

**Input**: Operator authorization to implement the `go` from `.specify/assessments/overlay-python-delivery/decision.md`: embed the ~13 KB Python overlay payload (script + six icons) in the binary and install it from memory when the user enables the family, with no runtime download.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Activate the Python overlay without a payload directory (Priority: P1)

A user installs the app (deb from CI or a local build), opens the panel and enables "Nautilus / Nemo / Caja". The extension and icons are installed from bytes that travel with the binary; no payload directory, no network, no manual step is needed.

**Why this priority**: this is the delivery gap the assess identified — today the command fails with a fixed "overlay payload is not available" unless someone stages the payload.

**Independent Test**: build the app, remove/rename any external payload directory and ensure `RCLONE_OVERLAY_PAYLOAD_DIR` is unset; call the install command against a temporary HOME and assert the three extension files and six icons exist; the Nemo lab validator must paint from that install.

**Acceptance Scenarios**:

1. **Given** no payload directory and no env override, **When** the user enables the Python family, **Then** the three extension files and the six hicolor icons are written from the embedded bytes.
2. **Given** the embedded install succeeded, **When** the Nemo lab validator runs, **Then** the fresh/expired/swap stages behave exactly as with the external payload.
3. **Given** an existing external payload directory, **When** the user enables the family, **Then** the chosen precedence rule is applied deterministically (see FR-006).

---

### User Story 2 - Keep the development override working (Priority: P2)

A developer iterates on the extension without rebuilding the binary: setting `RCLONE_OVERLAY_PAYLOAD_DIR` still selects that directory, and a distro subpackage can still install a payload under the XDG data dirs.

**Why this priority**: the assess keeps the env override and the distro subpackage option; the embedding must not make them unreachable.

**Independent Test**: point the env override at a temp payload with a distinguishable file, install, and assert those bytes (not the embedded ones) were used.

**Acceptance Scenarios**:

1. **Given** a valid override directory, **When** the user installs, **Then** the override bytes win per the precedence rule.
2. **Given** an invalid/incomplete override, **When** the user installs, **Then** the command fails with the existing fixed error and does not fall back silently (or falls back per FR-006, whichever the clarified rule says).

---

### User Story 3 - Uninstall and partial states stay honest (Priority: P3)

After an embedded install, removal deletes exactly those files; a partial install is not advertised as installed and can be repaired by enabling again.

**Why this priority**: closes the loop with the state query delivered in cycle 087 and the shared-icon retention from cycle 084.

**Independent Test**: install embedded, remove, assert all owned files are gone and foreign files survive; delete one extension file, assert the state query reports not installed and a reinstall repairs it.

**Acceptance Scenarios**:

1. **Given** an embedded install, **When** the user disables the family, **Then** the three extension files are removed and the shared icons follow the existing retention rule.
2. **Given** a partially deleted install, **When** the panel refreshes, **Then** the badge is "Não ativada" and enabling repairs all three files.

---

### Edge Cases

- `HOME`/`XDG_DATA_HOME` unavailable: the command keeps a fixed, secret-free error.
- Embedded bytes written to a read-only destination: the install fails with the fixed error; no partial files are left beyond the documented rollback.
- The external payload present but unreadable: treated per FR-006 precedence; never silently used.
- Binary built without the embedded assets (e.g., a source tarball missing `shell_integration/`): the build fails at compile time, not at runtime.
- Windows/macOS builds: out of scope; the command is Linux-only today.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The app MUST contain the Python overlay payload (script + six icons) compiled into the binary, with no runtime download.
- **FR-002**: Enabling the Python family MUST install the embedded script into the three per-user extension directories and the six icons into the hicolor theme, preserving atomic writes, rollback and idempotency.
- **FR-003**: The install MUST work with an unset `RCLONE_OVERLAY_PAYLOAD_DIR` and no external payload directory.
- **FR-004**: The existing fixed error strings MUST be preserved for the failure paths that remain (no home, write failure), with no path/secret leakage.
- **FR-005**: Removing the family MUST delete exactly the files installed by this feature and keep the shared-icon retention rule when Dolphin is still installed.
- **FR-006**: The precedence MUST be: (1) `RCLONE_OVERLAY_PAYLOAD_DIR` when set and valid (development override); (2) the embedded payload; (3) an XDG payload directory is legacy and has no code branch (a build without the embedded payload fails at compile time per FR-007, so this tier is unreachable by design). The rule MUST be documented in the command docs.
- **FR-007**: A binary compiled without the embedded assets MUST fail the build, not the first install.
- **FR-008**: The installed-state query MUST keep reporting "installed" only when the three extension files exist, and a reinstall MUST repair a partial install.

### Key Entities

- **Embedded payload**: the script and six SVGs compiled into the binary; versioned with the app.
- **External payload directory**: optional override (`RCLONE_OVERLAY_PAYLOAD_DIR` or `<XDG data>/rclone-desktop-integration/overlay-payload`) kept for development and distro subpackages.
- **Per-user install**: the three extension files plus the six hicolor icons.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: On a machine with no payload directory and no network, enabling the family installs three extension files and six icons; the Nemo lab validator paints the expected badges.
- **SC-006**: With `RCLONE_OVERLAY_PAYLOAD_DIR` set to a distinguishable payload, the override bytes win over the embedded ones (proven by a test).
- **SC-002**: The deb (or a local release build) contains the payload; a fresh install on a clean HOME needs no manual step.
- **SC-003**: Removing the family leaves no owned files and preserves Dolphin's shared icons when installed.
- **SC-004**: The full gate (`verify.sh`) stays green and the Python contract suite proves embedded completeness at build/test time.
- **SC-005**: A binary built from a source tree without `shell_integration/nautilus/` fails at compile time.

## Assumptions

- The assess decision (`.specify/assessments/overlay-python-delivery/decision.md`) remains the authority: embed, no runtime download.
- The payload is the current script + six icons (~13 KB); adding assets later is a code change with the same mechanism.
- The Tauri crate remains a separate workspace; the root `verify.sh` does not cover it, so the crate commands must run separately.
- Caja runtime stays `[NV]`; this feature does not change loader availability. (Cycle 090 update: Caja runtime was later validated in a disposable Ubuntu 24.04 sandbox with `python3-caja`; host loader availability is unchanged.)
