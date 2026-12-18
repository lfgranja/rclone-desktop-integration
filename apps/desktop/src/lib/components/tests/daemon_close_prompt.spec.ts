import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';

import DaemonClosePrompt from '../DaemonClosePrompt.svelte';

describe('DaemonClosePrompt', () => {
  it('renders the question with stop and keep choices, never promising login persistence', () => {
    const { body } = render(DaemonClosePrompt, {
      props: { open: true, onresolve: () => {} },
    });

    expect(body).toContain('data-testid="daemon-close-question"');
    expect(body).toContain('Manter o daemon do rclone rodando?');
    expect(body).toContain('data-testid="daemon-close-stop"');
    expect(body).toContain('Parar agora');
    expect(body).toContain('data-testid="daemon-close-keep"');
    expect(body).toContain('Manter até o logout');
    expect(body).toContain('login automático');
  });

  it('renders nothing while closed', () => {
    const { body } = render(DaemonClosePrompt, {
      props: { open: false, onresolve: () => {} },
    });

    expect(body).not.toContain('daemon-close-question');
  });
});
