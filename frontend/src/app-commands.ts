import { call, engine, native, on, type Snapshot, type View } from "./bridge";
import { enabled, inMenu, MENUS, onCommandsChange, register, replaceMenu, run, type Command } from "./commands";
import { DEMOS, openDemo } from "./demos";
import { ANDROID, MAC, chromeKind } from "./platform";
import { currentWindow } from "./titlebar";
import { zoomIn, zoomOut, zoomReset } from "./ui-scale";
import type { Ctx } from "./views/types";

export const SECTIONS: [string, string][] = [
  ["general", "General"],
  ["appearance", "Appearance"],
  ["model", "Language Model"],
  ["agents", "Agents"],
  ["assistant", "Assistant"],
  ["demos", "Demos"],
  ["apps", "Apps"],
  ["where", "Where to Look"],
  ["hotkeys", "Hotkeys"],
  ["about", "About"],
];

const SECTION_KEY = "formtray.section";

export function goToSection(key: string, ctx: Ctx, inSettings: boolean): void {
  if (inSettings) {
    if (native && MAC) void call("show", { view: "prefs" }).catch(() => undefined);
    const node = document.getElementById(`pf-${key}`);
    const shown = node && !node.hidden ? node : key === "assistant" ? document.getElementById("pf-model") : null;
    shown?.scrollIntoView({ block: "start", behavior: "smooth" });
    return;
  }
  try {
    localStorage.setItem(SECTION_KEY, key);
  } catch {
    return ctx.go("prefs");
  }
  ctx.go("prefs");
}

export function takeSection(): string | null {
  try {
    const key = localStorage.getItem(SECTION_KEY);
    localStorage.removeItem(SECTION_KEY);
    return key;
  } catch {
    return null;
  }
}

function edit(command: string): () => void {
  return () => {
    document.execCommand(command);
  };
}

const VIEW_ITEMS: [View, string][] = [
  ["switcher", "Switcher"],
  ["stack", "Stack"],
  ["apps", "Apps"],
  ["windows", "Windows"],
  ["widgets", "Widgets"],
];

/** FormTray's one command list: menus, shortcuts, the assistant and Android's menu row all read it. */
export function registerCommands(ctx: Ctx, inSettings: boolean): void {
  const win = currentWindow();
  const framed = inSettings && (chromeKind() === "own" || chromeKind() === "desktop");
  const list: Command[] = [
    { id: "file.settings", label: "Settings", menu: "File", shortcut: "Mod+,", enabled: () => !inSettings, run: () => ctx.go("prefs") },
    { id: "file.rescan", label: "Find Apps Again", menu: "File", separatorBefore: true, run: () => call("rescan").catch((e) => ctx.toast(String(e))) },
    { id: "file.updates", label: "Check for Updates in FormPortal", menu: "File", run: () => ctx.updates() },
    { id: "file.close", label: "Close Window", menu: "File", shortcut: "Mod+W", separatorBefore: true, assistant: false, run: () => ctx.dismiss() },
    { id: "file.quit", label: "Quit FormTray", menu: "File", shortcut: MAC ? undefined : "Mod+Q", assistant: false, enabled: () => native && !ANDROID, run: () => call("quit_formtray") },
    { id: "edit.undo", label: "Undo", menu: "Edit", shortcut: "Mod+Z", assistant: false, run: edit("undo") },
    { id: "edit.redo", label: "Redo", menu: "Edit", shortcut: "Mod+Shift+Z", assistant: false, run: edit("redo") },
    { id: "edit.cut", label: "Cut", menu: "Edit", shortcut: "Mod+X", separatorBefore: true, assistant: false, run: edit("cut") },
    { id: "edit.copy", label: "Copy", menu: "Edit", shortcut: "Mod+C", assistant: false, run: edit("copy") },
    { id: "edit.paste", label: "Paste", menu: "Edit", shortcut: "Mod+V", assistant: false, run: () => navigator.clipboard?.readText().then((t) => document.execCommand("insertText", false, t)).catch(() => undefined) },
    { id: "edit.select-all", label: "Select All", menu: "Edit", shortcut: "Mod+A", assistant: false, run: edit("selectAll") },
    ...VIEW_ITEMS.map(([view, label], i): Command => ({ id: `view.${view}`, label, menu: "View", order: i, run: () => ctx.go(view) })),
    { id: "view.zoom-in", label: "Zoom In", menu: "View", shortcut: "Mod+=", order: 10, separatorBefore: true, run: () => zoomIn() },
    { id: "view.zoom-out", label: "Zoom Out", menu: "View", shortcut: "Mod+-", order: 11, run: () => zoomOut() },
    { id: "view.zoom-reset", label: "Actual Size", menu: "View", shortcut: "Mod+0", order: 12, run: () => zoomReset() },
    ...SECTIONS.filter(([key]) => !ANDROID || (key !== "where" && key !== "hotkeys")).map(([key, label], i): Command => ({ id: `go.${key}`, label, menu: "Go", order: i, run: () => goToSection(key, ctx, inSettings) })),
    { id: "window.minimise", label: "Minimise", menu: "Window", shortcut: MAC ? "Mod+M" : undefined, assistant: false, enabled: () => framed && !!win, run: () => win?.minimize() },
    { id: "window.maximise", label: "Maximise or Restore", menu: "Window", assistant: false, enabled: () => framed && !!win, run: () => win?.toggleMaximize() },
    { id: "window.close", label: "Close Window", menu: "Window", separatorBefore: true, assistant: false, run: () => ctx.dismiss() },
    ...(ANDROID
      ? []
      : [{ id: "window.terminal", label: "Open Terminal", menu: "Window", separatorBefore: true, enabled: () => native, run: () => engine("agent_start", { id: "terminal" }).then(() => ctx.toast("A terminal is open in your home folder."), (e) => ctx.toast(`Could not open a terminal: ${String(e)}`)) }]),
    ...DEMOS.map((d): Command => ({ id: `help.demo-${d.id}`, label: `Demo: ${d.title}`, menu: "Help", run: () => openDemo(d.id).catch((e) => ctx.toast(String(e))) })),
    { id: "help.about", label: "About and Licences", menu: "Help", separatorBefore: true, run: () => goToSection("about", ctx, inSettings) },
  ];
  register(list);
  syncAppCommands(ctx.snap, ctx);
  if (MAC && native && inSettings) globalMenu();
}

/** macOS: the same list becomes the global menu bar, sent again whenever it changes; nothing is drawn in a window. */
function globalMenu(): void {
  let queued = false;
  const send = () => {
    queued = false;
    const menus = MENUS.map((name) => ({
      name,
      items: inMenu(name).map((c) => ({ id: c.id, label: c.label, shortcut: c.shortcut ?? null, enabled: enabled(c), separator: Boolean(c.separatorBefore) })),
    })).filter((m) => m.items.length > 0);
    call("app_menu", { menus }).catch(() => undefined);
  };
  onCommandsChange(() => {
    if (queued) return;
    queued = true;
    queueMicrotask(send);
  });
  send();
  void on<string>("menu:command", (id) => {
    void run(id);
  });
}

let appSignature = "";

export function syncAppCommands(snap: Snapshot, ctx: Ctx): void {
  const apps = snap.apps.filter((a) => a.installed && !a.hidden).sort((a, b) => a.name.localeCompare(b.name));
  const signature = apps.map((a) => `${a.id}:${a.name}`).join("|");
  if (signature === appSignature) return;
  appSignature = signature;
  replaceMenu("Apps", [
    { id: "app.all", label: "All Apps", menu: "Apps", order: -1, run: () => ctx.go("apps") },
    ...apps.map((a, i): Command => ({ id: `app.open-${a.id}`, label: `Open ${a.name}`, menu: "Apps", order: i, separatorBefore: i === 0, run: () => ctx.open(a.id) })),
  ]);
}
