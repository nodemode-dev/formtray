import { accentInk, DEFAULT_THEME, THEMES } from "./family-themes";

export const FORMTRAY_HUE = "#e08bd8";
export const EARLIER_THEME = "system";
export const THEME_EVENT = "formtray:theme";
const KEY = "formtray.theme";

const TOKENS = ["--ground", "--pane", "--float", "--control", "--control-hover", "--control-press", "--edge", "--edge-strong", "--sheen", "--ink", "--ink-soft", "--ink-faint", "--focus", "--select", "--shadow", "--glass-fill", "--glass-solid", "--accent", "--accent-ink"];

export function themeList(): { id: string; label: string }[] {
  return Object.entries(THEMES).map(([id, t]) => ({ id, label: t.label }));
}

function tokens(theme: string, accent: string): Record<string, string> {
  const t = THEMES[theme] ?? THEMES[DEFAULT_THEME];
  const v = t.vars;
  const light = Boolean(t.light);
  const oled = Boolean(t.oled);
  const tint = light ? "0 0 0" : "255 255 255";
  const hue = accent || FORMTRAY_HUE;
  return {
    "--ground": v["--bg-primary"],
    "--pane": v["--bg-secondary"],
    "--float": v["--bg-tertiary"],
    "--control": `rgb(${tint} / ${light ? 0.06 : 0.08})`,
    "--control-hover": `rgb(${tint} / ${light ? 0.1 : 0.14})`,
    "--control-press": `rgb(${tint} / ${light ? 0.16 : 0.2})`,
    "--edge": v["--border-color"],
    "--edge-strong": v["--border-light"],
    "--sheen": oled ? "rgb(255 255 255 / 0.06)" : light ? "rgb(255 255 255 / 0.6)" : "rgb(255 255 255 / 0.12)",
    "--ink": v["--text-primary"],
    "--ink-soft": v["--text-secondary"],
    "--ink-faint": v["--text-muted"],
    "--focus": v["--text-primary"],
    "--select": `rgb(${tint} / ${light ? 0.1 : 0.16})`,
    "--shadow": light ? "0 18px 48px rgb(0 0 0 / 0.16)" : "0 18px 48px rgb(0 0 0 / 0.35)",
    "--glass-fill": oled ? "#000000" : `color-mix(in srgb, ${v["--bg-secondary"]} 86%, transparent)`,
    "--glass-solid": oled ? "#000000" : `color-mix(in srgb, ${v["--bg-secondary"]} 96%, transparent)`,
    "--accent": hue,
    "--accent-ink": accentInk(hue),
  };
}

function write(root: HTMLElement, name: string, value: string) {
  if (root.dataset[name] !== value) root.dataset[name] = value;
}

function drop(root: HTMLElement, name: string) {
  if (name in root.dataset) delete root.dataset[name];
}

export function applyTheme(theme: string, accent: string, keep = true): void {
  const root = document.documentElement;
  const earlier = theme === EARLIER_THEME;
  const id = earlier || THEMES[theme] ? theme : DEFAULT_THEME;
  const want = earlier ? {} : tokens(id, accent);
  let changed = false;
  for (const name of TOKENS) {
    const value = (want as Record<string, string>)[name] ?? "";
    if (root.style.getPropertyValue(name) === value) continue;
    changed = true;
    if (value) root.style.setProperty(name, value);
    else root.style.removeProperty(name);
  }
  const scheme = earlier ? "" : THEMES[id].light ? "light" : "dark";
  if (root.style.colorScheme !== scheme) root.style.colorScheme = scheme;
  if (earlier) {
    drop(root, "formTheme");
    drop(root, "tone");
  } else {
    write(root, "formTheme", id);
    write(root, "tone", scheme);
  }
  if (changed) document.dispatchEvent(new CustomEvent(THEME_EVENT));
  if (!keep) return;
  try {
    localStorage.setItem(KEY, JSON.stringify({ theme: id, accent }));
  } catch {
    return;
  }
}

export function bootTheme(): void {
  try {
    const saved = JSON.parse(localStorage.getItem(KEY) ?? "null") as { theme?: unknown; accent?: unknown } | null;
    if (saved && typeof saved.theme === "string") applyTheme(saved.theme, typeof saved.accent === "string" ? saved.accent : "", false);
  } catch {
    return;
  }
}
