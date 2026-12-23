import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';

import FirstRunSetup from '../FirstRunSetup.svelte';
import {
  MockSetupClient,
  createSetupStore,
  mockSetupDiagnostics,
} from '../../stores/setup.svelte';
import type { SetupDiagnostics } from '../../api/setup';

async function storeWith(diagnostics: SetupDiagnostics) {
  const client = new MockSetupClient();
  client.setDiagnostics(diagnostics);
  const store = createSetupStore(client);
  await store.refresh();
  return store;
}

describe('FirstRunSetup', () => {
  it('lists missing preconditions with the exact external commands (fedora)', async () => {
    const { body } = render(FirstRunSetup, {
      props: { setup: await storeWith(mockSetupDiagnostics(false)) },
    });

    expect(body).toContain('data-testid="first-run-setup"');
    expect(body).toContain('Diagnóstico de primeira execução');
    expect(body).toContain('Raiz da credencial resolvida');
    expect(body).toContain('sudo dnf install rclone');
    expect(body).toContain('RCLONE_CREDENTIAL_ROOT="$HOME/.config/rclone-desktop-integration"');
    expect(body).toContain('chmod 600 "$RCLONE_CREDENTIAL_ROOT/rclone-rc"');
    expect(body).toContain('rclone rcd --rc-addr 127.0.0.1:5572');
    expect(body).toContain('data-testid="first-run-setup-recheck"');
    // Spec 011: every manual command block is copyable from the window.
    expect(body).toContain('data-testid="first-run-setup-copy"');
    expect(body).toContain('Copiar comando');
    // A11y: each copy button names its block, so no two buttons share an accessible name.
    expect(body).toContain('aria-label="Copiar comando: Instalar o rclone"');
    // Spec 010: the GUI offers the fix for each resolvable item; the
    // daemon start stays hidden until binary+credential+endpoint hold.
    expect(body).toContain('data-testid="first-run-setup-action-binary"');
    expect(body).toContain('data-testid="first-run-setup-action-credential"');
    expect(body).not.toContain('first-run-setup-action-daemon-start');
  });

  it('shows the apt command on debian and the newline class distinctly', async () => {
    const diagnostics: SetupDiagnostics = {
      ready: false,
      family: 'debian',
      checks: [
        { id: 'rclone_binary', status: 'missing' },
        { id: 'credential_env', status: 'ok' },
        { id: 'credential_file', status: 'trailing_newline' },
        { id: 'endpoint', status: 'ok' },
        { id: 'daemon_port', status: 'refused' },
      ],
    };
    const { body } = render(FirstRunSetup, {
      props: { setup: await storeWith(diagnostics) },
    });

    expect(body).toContain('sudo apt install rclone');
    expect(body).not.toContain('sudo dnf install rclone');
    expect(body).toContain('Termina com newline');
  });

  it('shows the ready orientation instead of the checklist', async () => {
    const { body } = render(FirstRunSetup, {
      props: { setup: await storeWith(mockSetupDiagnostics(true)) },
    });

    expect(body).toContain('data-testid="first-run-setup-ready"');
    expect(body).toContain('Feche e reabra o app');
    expect(body).not.toContain('first-run-setup-checks');
  });

  it('shows chmod-only guidance for an over-permissive credential file', async () => {
    const diagnostics: SetupDiagnostics = {
      ready: false,
      family: 'unknown',
      checks: [
        { id: 'rclone_binary', status: 'ok' },
        { id: 'credential_env', status: 'ok' },
        { id: 'credential_file', status: 'permission_too_open' },
        { id: 'endpoint', status: 'ok' },
        { id: 'daemon_port', status: 'accepting' },
      ],
    };
    const { body } = render(FirstRunSetup, {
      props: { setup: await storeWith(diagnostics) },
    });

    expect(body).toContain('Permissão aberta demais (precisa 0600)');
    expect(body).toContain('chmod 600 "$RCLONE_CREDENTIAL_ROOT/rclone-rc"');
    expect(body).not.toContain('printf');
  });

  it('offers starting the supervised daemon in the ready state while the port refuses', async () => {
    const diagnostics: SetupDiagnostics = {
      ready: true,
      family: 'fedora',
      checks: [
        { id: 'rclone_binary', status: 'ok' },
        { id: 'credential_env', status: 'ok' },
        { id: 'credential_file', status: 'ok' },
        { id: 'endpoint', status: 'ok' },
        { id: 'daemon_port', status: 'refused' },
      ],
    };
    const { body } = render(FirstRunSetup, {
      props: { setup: await storeWith(diagnostics) },
    });

    expect(body).toContain('data-testid="first-run-setup-ready"');
    expect(body).toContain('data-testid="first-run-setup-action-daemon-start"');
    expect(body).toContain('Subir daemon');
  });

  it('does not offer starting the daemon when systemd is unavailable', async () => {
    const diagnostics: SetupDiagnostics = {
      ready: false,
      family: 'fedora',
      checks: [
        { id: 'rclone_binary', status: 'ok' },
        { id: 'credential_env', status: 'ok' },
        { id: 'credential_file', status: 'ok' },
        { id: 'endpoint', status: 'ok' },
        { id: 'daemon_port', status: 'refused' },
        { id: 'systemd', status: 'unavailable' },
      ],
    };
    const { body } = render(FirstRunSetup, {
      props: { setup: await storeWith(diagnostics) },
    });

    expect(body).toContain('Systemd de usuário');
    expect(body).toContain('Indisponível');
    expect(body).not.toContain('first-run-setup-action-daemon-start');
  });

  it('offers stopping the supervised daemon while the port accepts and the panel is not ready', async () => {
    const diagnostics: SetupDiagnostics = {
      ready: false,
      family: 'fedora',
      checks: [
        { id: 'rclone_binary', status: 'ok' },
        { id: 'credential_env', status: 'ok' },
        { id: 'credential_file', status: 'file_missing' },
        { id: 'endpoint', status: 'ok' },
        { id: 'daemon_port', status: 'accepting' },
      ],
    };
    const { body } = render(FirstRunSetup, {
      props: { setup: await storeWith(diagnostics) },
    });

    expect(body).toContain('data-testid="first-run-setup-action-daemon-stop"');
    expect(body).toContain('Parar daemon');
    expect(body).toContain('data-testid="first-run-setup-action-credential"');
  });
});
