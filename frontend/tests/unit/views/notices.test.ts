import { afterEach, describe, expect, it, vi } from 'vitest';

type Invoke = (cmd: string, args?: Record<string, unknown>) => Promise<unknown>;

afterEach(() => {
  document.body.innerHTML = '';
  delete (window as unknown as { __TAURI__?: unknown }).__TAURI__;
  vi.resetModules();
});

async function panelWith(invoke?: Invoke) {
  vi.resetModules();
  if (invoke) {
    (window as unknown as { __TAURI__: unknown }).__TAURI__ = { core: { invoke }, event: { listen: async () => () => undefined } };
  }
  const { noticesPanel } = await import('../../../src/views/notices');
  const panel = noticesPanel();
  document.body.append(panel);
  return panel;
}

function open(panel: HTMLDetailsElement, on = true) {
  panel.open = on;
  panel.dispatchEvent(new Event('toggle'));
}

const shown = (panel: HTMLElement) => panel.querySelector('pre')?.textContent ?? '';

describe('Third-party notices in Settings > About', () => {
  it('shows the licence text the app reads from its notices file when opened', async () => {
    const invoke = vi.fn<Invoke>(async () => 'crate: serde 1.0.0\nLicence: MIT OR Apache-2.0\n');
    const panel = await panelWith(invoke);
    expect(invoke).not.toHaveBeenCalled();
    open(panel);
    await vi.waitFor(() => expect(shown(panel)).toBe('crate: serde 1.0.0\nLicence: MIT OR Apache-2.0\n'));
    expect(invoke).toHaveBeenCalledWith('notices', undefined);
  });

  it('reads the file once however many times the section is opened', async () => {
    const invoke = vi.fn<Invoke>(async () => 'the notices');
    const panel = await panelWith(invoke);
    open(panel);
    await vi.waitFor(() => expect(shown(panel)).toBe('the notices'));
    open(panel, false);
    open(panel);
    expect(invoke).toHaveBeenCalledTimes(1);
  });

  it('says what went wrong when the file is missing and tries again on the next opening', async () => {
    const invoke = vi.fn<Invoke>().mockRejectedValueOnce('THIRD-PARTY-NOTICES.txt is missing from this copy of FormTray.').mockResolvedValue('found it');
    const panel = await panelWith(invoke);
    open(panel);
    await vi.waitFor(() => expect(shown(panel)).toBe('THIRD-PARTY-NOTICES.txt is missing from this copy of FormTray.'));
    open(panel, false);
    open(panel);
    await vi.waitFor(() => expect(shown(panel)).toBe('found it'));
  });

  it('in the browser preview names the file the app carries instead', async () => {
    const panel = await panelWith();
    open(panel);
    await vi.waitFor(() => expect(shown(panel)).toContain('THIRD-PARTY-NOTICES.txt'));
    expect(shown(panel)).toContain('browser preview');
  });
});
