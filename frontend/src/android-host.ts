type Shell = { invoke(token: string, cmd: string, args: string): void };
type Listener = (e: { payload: unknown }) => void;

const page = window as unknown as Record<string, unknown> & { FormtrayAndroid?: Shell };
const shell = page.FormtrayAndroid;

/** Android: the app's WebView offers the same invoke and listen calls the desktop shell does, answered in Kotlin. */
if (shell) {
  const waiting = new Map<string, { ok(v: unknown): void; fail(e: unknown): void }>();
  const listeners = new Map<string, Listener[]>();
  let serial = 0;
  page.__formtrayAndroidDone = (token: string, body: string) => {
    const pending = waiting.get(token);
    if (!pending) return;
    waiting.delete(token);
    const answer = JSON.parse(body) as { ok?: unknown; error?: string };
    if (typeof answer.error === "string") pending.fail(answer.error);
    else pending.ok(answer.ok ?? null);
  };
  page.__formtrayAndroidEmit = (name: string, body: string) => {
    const payload = (JSON.parse(body) as { p: unknown }).p;
    for (const cb of listeners.get(name) ?? []) cb({ payload });
  };
  page.__FORMTRAY_ANDROID__ = {
    core: {
      invoke: (cmd: string, args?: Record<string, unknown>) =>
        new Promise((ok, fail) => {
          serial += 1;
          const token = `t${serial}`;
          waiting.set(token, { ok, fail });
          shell.invoke(token, cmd, JSON.stringify(args ?? {}));
        }),
    },
    event: {
      listen: async (name: string, cb: Listener) => {
        const list = listeners.get(name) ?? [];
        list.push(cb);
        listeners.set(name, list);
        return () => listeners.set(name, (listeners.get(name) ?? []).filter((x) => x !== cb));
      },
    },
  };
}

export {};
