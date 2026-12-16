import { icons } from "./icons";
import { menuBar } from "./menubar";
import { chromeKind } from "./platform";
import { el, iconButton } from "./ui";

type TauriWindow = { minimize(): Promise<void>; toggleMaximize(): Promise<void>; isMaximized(): Promise<boolean>; onResized(cb: () => void): Promise<unknown> };

export function currentWindow(): TauriWindow | null {
  const api = (window as unknown as { __TAURI__?: { window?: { getCurrentWindow?: () => TauriWindow } } }).__TAURI__?.window;
  return api?.getCurrentWindow ? api.getCurrentWindow() : null;
}

/**
 * The window's own chrome. Settings on Linux and Windows: one row with the icon, the menus, the centred title and the
 * window buttons. Linux with the desktop's titlebar: the menus in a row of their own. Android: the full menu row on
 * every form factor. macOS and the panels: nothing.
 */
export function windowChrome(title: string, close: () => void, settings: boolean): HTMLElement | null {
  const kind = chromeKind();
  if (kind === "android") {
    const row = el("div", "mb-row");
    row.append(menuBar());
    return row;
  }
  if (!settings) return null;
  if (kind === "desktop") {
    const row = el("div", "mb-row");
    row.append(menuBar());
    return row;
  }
  if (kind !== "own") return null;
  const win = currentWindow();
  const bar = el("header", "tb");
  bar.setAttribute("data-tauri-drag-region", "");
  const mark = el("span", "app-icon tb-icon");
  for (const [src, tone] of [["/apps/formtray.webp", "ai-dark"], ["/apps/formtray-light.webp", "ai-light"]]) {
    const img = el("img", tone);
    img.alt = "";
    img.width = 18;
    img.height = 18;
    img.draggable = false;
    img.src = src;
    mark.append(img);
  }
  const name = el("span", "tb-title", title);
  name.setAttribute("data-tauri-drag-region", "");
  const buttons = el("span", "tb-buttons");
  const max = iconButton(icons.maximise, "Maximise", () => void win?.toggleMaximize(), "tb-btn");
  const syncMax = () =>
    void win?.isMaximized().then((on) => {
      const label = on ? "Restore" : "Maximise";
      if (max.getAttribute("aria-label") === label) return;
      max.innerHTML = on ? icons.restore : icons.maximise;
      max.title = label;
      max.setAttribute("aria-label", label);
    });
  void win?.onResized(syncMax);
  syncMax();
  buttons.append(iconButton(icons.minimise, "Minimise", () => void win?.minimize(), "tb-btn"), max, iconButton(icons.close, "Close", close, "tb-btn tb-close"));
  bar.append(mark, menuBar(), name, buttons);
  return bar;
}
