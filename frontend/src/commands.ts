import { MAC } from "./platform";

export type Command = {
  id: string;
  label: string;
  menu: string;
  shortcut?: string;
  enabled?: () => boolean;
  run: () => unknown;
  assistant?: boolean;
  separatorBefore?: boolean;
  order?: number;
};

export const MENUS = ["File", "Edit", "View", "Apps", "Go", "Window", "Help"] as const;

export const commands: Command[] = [];
const changed = new Set<() => void>();

export function register(list: Command[]): void {
  for (const c of list) {
    const at = commands.findIndex((x) => x.id === c.id);
    if (at >= 0) commands[at] = c;
    else commands.push(c);
  }
  for (const done of changed) done();
}

export function replaceMenu(menu: string, list: Command[]): void {
  for (let i = commands.length - 1; i >= 0; i -= 1) if (commands[i].menu === menu) commands.splice(i, 1);
  register(list);
}

export function onCommandsChange(done: () => void): void {
  changed.add(done);
}

export function find(id: string): Command | undefined {
  return commands.find((c) => c.id === id);
}

export function enabled(c: Command): boolean {
  return c.enabled ? c.enabled() : true;
}

export async function run(id: string): Promise<boolean> {
  const c = find(id);
  if (!c || !enabled(c)) return false;
  await c.run();
  return true;
}

export function inMenu(menu: string): Command[] {
  return commands.filter((c) => c.menu === menu).sort((a, b) => (a.order ?? 0) - (b.order ?? 0));
}

export function shortcutText(shortcut: string | undefined): string {
  if (!shortcut) return "";
  return shortcut.split("+").map((part) => (part === "Mod" ? (MAC ? "Cmd" : "Ctrl") : part)).join("+");
}

function matches(shortcut: string, e: KeyboardEvent): boolean {
  const parts = shortcut.split("+");
  const key = parts[parts.length - 1].toLowerCase();
  const mod = parts.includes("Mod");
  const shift = parts.includes("Shift");
  const alt = parts.includes("Alt");
  const modDown = MAC ? e.metaKey : e.ctrlKey;
  return modDown === mod && e.shiftKey === shift && e.altKey === alt && e.key.toLowerCase() === key;
}

export function onShortcut(e: KeyboardEvent, handled: (shortcut: string) => boolean): boolean {
  for (const c of commands) {
    if (!c.shortcut || !handled(c.shortcut) || !matches(c.shortcut, e) || !enabled(c)) continue;
    void c.run();
    return true;
  }
  return false;
}

export function toolName(id: string): string {
  return id.replace(/[^a-zA-Z0-9_-]/g, "_");
}
