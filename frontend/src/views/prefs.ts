import { native, VIEWS, call, engine, type AppState, type DesktopEntryStatus, type Prefs, type ShellInfo, type Snapshot, type View } from "../bridge";
import { registerCommands, syncAppCommands, takeSection } from "../app-commands";
import { DEMOS, openDemo } from "../demos";
import { ANDROID, chromeKind } from "../platform";
import { windowChrome } from "../titlebar";
import { modelSections, type ModelSections } from "./model";
import { icons } from "../icons";
import { appIcon, appName, el, iconButton, prettyChord } from "../ui";
import { EARLIER_THEME, FORMTRAY_HUE, themeList } from "../theme";
import { readScale, setScale, syncScale, UI_SCALE_EVENT, UI_SCALE_MAX, UI_SCALE_MIN, UI_SCALE_PRESETS } from "../ui-scale";
import { settingsPair } from "../prefs-rail";
import { noticesPanel } from "./notices";
import type { Ctx, ViewModule } from "./types";

const ACTION_NAMES: Record<string, string> = {
  switcher: "Switcher (hold, then tap)",
  summon: "Show the last view",
  "view-switcher": "Switcher view",
  "view-stack": "Stack view",
  "view-apps": "Apps view",
  "view-windows": "Windows view",
  "view-widgets": "Widgets view",
};

const VIEW_LABELS: Partial<Record<View, string>> = {
  widgets: "Widgets",
  apps: "Apps",
  switcher: "Switcher",
  stack: "Stack",
  windows: "Windows",
};

export function prefsView(): ViewModule {
  let ctx: Ctx;
  let defaultView: HTMLSelectElement;
  let login: HTMLInputElement;
  let locations: HTMLTextAreaElement;
  let keys: HTMLElement;
  let about: HTMLElement;
  let appList: HTMLElement;
  let themeSelect: HTMLSelectElement;
  let earlierOption: HTMLOptionElement;
  let accentInput: HTMLInputElement;
  let sizePreset: HTMLSelectElement;
  let sizeCustom: HTMLInputElement;
  let capturing: string | null = null;
  let keySignature = "";
  let ai: ModelSections;
  let reach: (id: string) => void = () => undefined;
  const rows = new Map<string, { row: HTMLElement; show: HTMLInputElement; pin: HTMLInputElement; where: HTMLElement }>();

  function draft(): Prefs {
    const p = ctx.snap.prefs;
    const hidden = [...rows].filter(([, r]) => !r.show.checked).map(([id]) => id);
    const pinnedNow = [...rows].filter(([, r]) => r.pin.checked).map(([id]) => id);
    const pinned = [...p.pinned.filter((id) => pinnedNow.includes(id)), ...pinnedNow.filter((id) => !p.pinned.includes(id))];
    return {
      ...p,
      default_view: defaultView.value as View,
      open_at_login: login.checked,
      theme: themeSelect.value,
      hidden,
      pinned,
      locations: locations.value.split("\n").map((s) => s.trim()).filter(Boolean),
    };
  }

  const save = () => ctx.savePrefs(draft());

  function showScale(scale: number) {
    const preset = UI_SCALE_PRESETS.find((p) => Math.abs(p - scale) < 0.001);
    const choice = preset === undefined ? "custom" : String(preset);
    if (sizePreset.value !== choice) sizePreset.value = choice;
    const percent = String(Math.round(scale * 100));
    if (document.activeElement !== sizeCustom && sizeCustom.value !== percent) sizeCustom.value = percent;
  }

  function section(key: string, title: string, ...children: Node[]): HTMLElement {
    const s = el("section", "pf-section");
    s.id = `pf-${key}`;
    s.append(el("h2", "pf-h", title), ...children);
    return s;
  }

  function showSection(key: string | null) {
    if (!key) return;
    requestAnimationFrame(() => reach(key));
  }

  function field(label: string, control: HTMLElement, hint = ""): HTMLElement {
    const f = el("label", "pf-field");
    const text = el("span", "pf-label", label);
    f.append(text, control);
    if (hint) f.append(el("span", "pf-hint", hint));
    return f;
  }

  function capture(action: string, button: HTMLButtonElement) {
    capturing = action;
    button.textContent = "Press the new keys, or Esc";
    button.classList.add("is-capturing");
    void call("pause_hotkeys", { paused: true });
  }

  function finishCapture() {
    capturing = null;
    keySignature = "";
    void call("pause_hotkeys", { paused: false });
    void renderKeys(ctx.snap);
  }

  function onCapture(e: KeyboardEvent) {
    if (!capturing) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    if (e.key === "Escape") return finishCapture();
    if (["Shift", "Control", "Alt", "Meta", "AltGraph", "CapsLock"].includes(e.key)) return;
    const mods: string[] = [];
    if (e.ctrlKey) mods.push("Control");
    if (e.shiftKey) mods.push("Shift");
    if (e.altKey) mods.push("Alt");
    if (e.metaKey) mods.push("Super");
    if (!mods.some((m) => m !== "Shift")) {
      ctx.toast(ctx.snap.platform === "macos" ? "Hold Control, Option or Command with the key." : "Hold Ctrl, Alt or the Windows key with the key.");
      return;
    }
    const action = capturing;
    const chord = [...mods, e.code].join("+");
    capturing = null;
    call<Snapshot>("set_hotkey", { action, chord })
      .then((next) => {
        ctx.snap = next;
      })
      .catch((err) => ctx.toast(String(err)))
      .finally(finishCapture);
  }

  async function renderKeys(snap: Snapshot) {
    const info = await call<ShellInfo>("shell_info");
    const signature = JSON.stringify([snap.hotkeys, snap.prefs.hotkeys, info.issues, capturing]);
    if (signature === keySignature) return;
    keySignature = signature;
    keys.replaceChildren();
    for (const action of Object.keys(ACTION_NAMES)) {
      const chord = snap.hotkeys[action];
      if (!chord) continue;
      const row = el("div", "pf-key");
      const change = el("button", "pf-kbd pf-kbd-btn", prettyChord(chord, snap.platform));
      change.type = "button";
      change.title = "Change this hotkey";
      change.addEventListener("click", () => capture(action, change));
      const acts = el("span", "pf-key-acts");
      acts.append(change);
      if (snap.prefs.hotkeys[action]) {
        const reset = el("button", "pf-reset", "Default");
        reset.type = "button";
        reset.addEventListener("click", () => {
          call<Snapshot>("set_hotkey", { action, chord: "" })
            .then((next) => {
              ctx.snap = next;
              keySignature = "";
              void renderKeys(next);
            })
            .catch((err) => ctx.toast(String(err)));
        });
        acts.append(reset);
      }
      row.append(el("span", "pf-key-name", ACTION_NAMES[action]), acts);
      keys.append(row);
    }
    for (const issue of info.issues) {
      keys.append(el("p", "pf-warn", `${ACTION_NAMES[issue.action] ?? issue.action}: ${prettyChord(issue.chord, snap.platform)} could not be registered (${issue.reason}).`));
    }
    if (info.wayland) {
      keys.append(el("p", "pf-hint", "Wayland has no global hotkeys for apps. Bind these commands in your desktop's keyboard settings: formtray --view apps, formtray --view switcher, formtray --view stack, formtray --view windows, formtray --view widgets."));
    }
    about.textContent = `FormTray ${info.version} · ${info.glass === "liquid" ? "Glass" : info.glass === "vibrancy" ? "macOS vibrancy" : info.glass === "acrylic" ? "Windows acrylic" : "solid panels"} · ${native ? snap.platform : "browser preview"}`;
  }

  function buildRow(app: AppState) {
    const row = el("div", "pf-app");
    const show = el("input", "switch");
    show.type = "checkbox";
    show.addEventListener("change", save);
    const pin = el("input", "switch");
    pin.type = "checkbox";
    pin.addEventListener("change", save);
    const where = el("span", "pf-where");
    const name = el("span", "pf-app-name");
    name.append(appName("strong", "", app), where);
    row.append(appIcon(app, "s"), name, show, pin);
    rows.set(app.id, { row, show, pin, where });
    appList.append(row);
    return rows.get(app.id)!;
  }

  function syncRows(snap: Snapshot) {
    const apps = snap.apps.filter((a) => a.id !== "formtray");
    const live = new Set(apps.map((a) => a.id));
    for (const [id, r] of rows) {
      if (live.has(id)) continue;
      r.row.remove();
      rows.delete(id);
    }
    for (const app of apps) {
      const r = rows.get(app.id) ?? buildRow(app);
      r.show.setAttribute("aria-label", `Show ${app.name}`);
      r.pin.setAttribute("aria-label", `${app.name} in menu bar`);
      if (document.activeElement !== r.show) r.show.checked = !app.hidden;
      if (document.activeElement !== r.pin) r.pin.checked = snap.prefs.pinned.includes(app.id);
      const where = app.running ? "Open now" : app.installed ? (app.path ?? "Installed") : "Not found on this computer";
      if (r.where.textContent !== where) r.where.textContent = where;
      r.row.classList.toggle("is-missing", !app.installed);
    }
    let prev: Element = appList.firstElementChild as Element;
    for (const app of apps) {
      const r = rows.get(app.id)!;
      if (prev.nextElementSibling !== r.row) prev.after(r.row);
      prev = r.row;
    }
  }

  return {
    mount(root, c) {
      ctx = c;
      root.classList.add("v-prefs");
      const closeSettings = () => {
        if (capturing) finishCapture();
        ctx.dismiss();
      };
      registerCommands(ctx, true);
      const chrome = windowChrome("FormTray Settings", closeSettings, true);
      const head = el("header", "pn-head");
      head.setAttribute("data-tauri-drag-region", "");
      head.append(el("h1", "pn-title", "FormTray Settings"), iconButton(icons.close, "Close", closeSettings, "pf-close"));
      const kind = chromeKind();
      head.hidden = kind === "own" || kind === "desktop";
      const titlebar = el("input", "switch");
      titlebar.type = "checkbox";
      const titlebarField = field("Use the desktop's titlebar", titlebar, "Off: FormTray draws one titlebar with the menus in it. On: the desktop's own titlebar, with the menus in a row under it. Settings opens again to change it.");
      titlebarField.hidden = !(kind === "own" || kind === "desktop") || ctx.snap.platform !== "linux";
      titlebar.checked = kind === "desktop";
      titlebar.addEventListener("change", () => {
        titlebar.disabled = true;
        engine("titlebar_set", { desktop: titlebar.checked }).catch((err) => {
          titlebar.checked = !titlebar.checked;
          titlebar.disabled = false;
          ctx.toast(`Could not change the titlebar: ${String(err)}`);
        });
      });
      ai = modelSections(ctx, field);

      defaultView = el("select", "pf-select");
      const ordered = ["widgets", ...VIEWS.filter((v) => v !== "widgets")] as View[];
      for (const v of ordered) {
        const o = el("option", "", VIEW_LABELS[v] ?? v);
        o.value = v;
        defaultView.append(o);
      }
      defaultView.addEventListener("change", save);
      login = el("input", "switch");
      login.type = "checkbox";
      login.addEventListener("change", () => {
        void save().then(() => {
          login.checked = ctx.snap.prefs.open_at_login;
        });
      });
      const menuEntry = el("input", "switch");
      menuEntry.type = "checkbox";
      const menuField = field("Add to the applications menu (AppImage)", menuEntry, "FormTray keeps an entry for this AppImage in your applications menu. Turning it off removes the entry.");
      menuField.hidden = true;
      menuEntry.addEventListener("change", () => {
        call<DesktopEntryStatus>("desktop_entry_set", { on: menuEntry.checked })
          .then((s) => {
            menuEntry.checked = s.enabled;
          })
          .catch((err) => ctx.toast(String(err)));
      });
      void call<DesktopEntryStatus | undefined>("desktop_entry_status").then((s) => {
        if (!s) return;
        menuEntry.checked = s.enabled;
        menuField.hidden = !s.appimage;
      });
      themeSelect = el("select", "pf-select");
      for (const t of themeList()) {
        const o = el("option", "", t.label);
        o.value = t.id;
        themeSelect.append(o);
      }
      earlierOption = el("option", "", "Light or dark with the system (earlier look)");
      earlierOption.value = EARLIER_THEME;
      earlierOption.hidden = true;
      themeSelect.append(earlierOption);
      themeSelect.addEventListener("change", save);
      accentInput = el("input", "pf-color");
      accentInput.type = "color";
      accentInput.setAttribute("aria-label", "Accent colour");
      accentInput.addEventListener("change", () => ctx.savePrefs({ ...draft(), accent: accentInput.value }));
      const accentReset = el("button", "pf-reset", "Default");
      accentReset.type = "button";
      accentReset.addEventListener("click", () => ctx.savePrefs({ ...draft(), accent: FORMTRAY_HUE }));
      const accentControl = el("span", "pf-theme");
      accentControl.append(accentInput, accentReset);
      document.addEventListener(UI_SCALE_EVENT, (e) => showScale((e as CustomEvent<{ scale: number }>).detail.scale));

      sizePreset = el("select", "pf-select");
      for (const preset of UI_SCALE_PRESETS) {
        const o = el("option", "", `${Math.round(preset * 100)}%`);
        o.value = String(preset);
        sizePreset.append(o);
      }
      const custom = el("option", "", "Custom");
      custom.value = "custom";
      sizePreset.append(custom);
      sizeCustom = el("input", "pf-number");
      sizeCustom.type = "number";
      sizeCustom.min = String(UI_SCALE_MIN * 100);
      sizeCustom.max = String(UI_SCALE_MAX * 100);
      sizeCustom.step = "5";
      sizeCustom.setAttribute("aria-label", "Interface size in percent");
      sizePreset.addEventListener("change", () => {
        if (sizePreset.value === "custom") return sizeCustom.focus();
        void setScale(Number(sizePreset.value)).then(showScale);
      });
      sizeCustom.addEventListener("change", () => {
        void setScale(Number(sizeCustom.value) / 100).then(showScale);
      });
      const sizeControl = el("span", "pf-size");
      sizeControl.append(sizePreset, sizeCustom, el("span", "pf-unit", "%"));
      const sizeField = field("Interface size", sizeControl, "Makes the panels and Settings larger or smaller, from 50 to 200%. Ctrl or Cmd with + and - change it, and 0 goes back to 100%.");
      showScale(readScale());
      void syncScale().then(showScale);

      const list = el("div", "pf-apps");
      appList = list;
      const legend = el("div", "pf-app pf-legend");
      legend.append(el("span", "", ""), el("span", "", "App"), el("span", "", "Show"), el("span", "", ANDROID ? "Pinned" : "In menu bar"));
      list.append(legend);

      locations = el("textarea", "pf-text");
      locations.rows = 3;
      locations.placeholder = "One folder per line, for apps kept outside the usual places";
      locations.addEventListener("change", save);
      const rescan = el("button", "btn", "Find apps again");
      rescan.type = "button";
      rescan.addEventListener("click", () => call("rescan"));
      const updates = el("button", "btn", "Check for updates in FormPortal");
      updates.type = "button";
      updates.addEventListener("click", () => ctx.updates());

      const demos = el("div", "pf-demos");
      for (const demo of DEMOS) {
        const card = el("button", "pf-demo");
        card.type = "button";
        card.dataset.demo = demo.id;
        card.innerHTML = demo.art;
        const text = el("span", "pf-demo-text");
        text.append(el("strong", "", demo.title), el("span", "pf-hint", demo.line));
        card.append(text);
        card.addEventListener("click", () => {
          openDemo(demo.id).catch((err) => ctx.toast(String(err)));
        });
        demos.append(card);
      }
      const demoNote = el("p", "pf-hint", "Each demo opens in its own window on sample apps. Nothing is launched, and your apps and settings are not changed. Close the window to leave it.");

      keys = el("div", "pf-keys");
      const brand = el("div", "pf-brand");
      const mark = el("span", "app-icon pf-brand-icon");
      for (const [src, tone] of [["/apps/formtray.webp", "ai-dark"], ["/apps/formtray-light.webp", "ai-light"]]) {
        const img = el("img", tone);
        img.alt = "";
        img.width = 28;
        img.height = 28;
        img.draggable = false;
        img.src = src;
        mark.append(img);
      }
      const by = el("span", "pf-brand-by", "by nodemode.ai");
      by.translate = false;
      brand.append(mark, el("strong", "", "FormTray"), by);
      about = el("p", "pf-hint");
      const credit = el("p", "pf-hint", "Copyright 2026 NodeAgentc, Inc. Apache License 2.0; the LICENSE and THIRD-PARTY-NOTICES.txt files are beside the app.");
      credit.translate = false;

      const loginField = field("Open at login", login, "Off by default. FormTray waits in the menu bar until a hotkey or the Dock icon calls it.");
      loginField.hidden = ANDROID;
      const assistantSection = section("assistant", "Assistant", ...ai.assistant);
      assistantSection.hidden = true;
      ai.onAssistant((on) => {
        assistantSection.hidden = !on;
      });
      const whereSection = section("where", "Where to look", locations, rescan);
      const keysSection = section("hotkeys", "Hotkeys", keys);
      whereSection.hidden = keysSection.hidden = ANDROID;
      const body = el("div", "pf-body");
      body.append(
        section("general", "General", field("Opens with", defaultView, "The view FormTray shows when it starts."), loginField, sizeField, titlebarField, menuField),
        section("appearance", "Appearance", field("Theme", themeSelect, "26 themes, light and dark. FORM-DARK is the default."), field("Accent colour", accentControl, "Used for switches and the selected category. Text on it turns black or white so it stays readable.")),
        section("model", "Language model", ...ai.model),
        section("agents", "Agents", ...ai.agents),
        assistantSection,
        section("demos", "Demos", demos, demoNote),
        section("apps", "Apps", list),
        whereSection,
        keysSection,
        section("about", "About", brand, about, credit, noticesPanel(), updates),
      );
      const pair = settingsPair(body);
      reach = pair.show;
      root.append(...(chrome ? [chrome] : []), head, pair.root);
      ai.refresh();
      showSection(takeSection());
      window.addEventListener("keydown", onCapture, true);
      window.addEventListener("blur", () => {
        if (capturing) finishCapture();
      });
      this.update(ctx.snap);
    },
    update(snap) {
      ctx.snap = snap;
      if (document.activeElement !== defaultView) defaultView.value = snap.prefs.default_view;
      if (document.activeElement !== login) login.checked = snap.prefs.open_at_login;
      earlierOption.hidden = snap.prefs.theme !== EARLIER_THEME;
      if (themeSelect.value !== snap.prefs.theme) themeSelect.value = [...themeSelect.options].some((o) => o.value === snap.prefs.theme) ? snap.prefs.theme : "form-dark";
      const accent = snap.prefs.accent || FORMTRAY_HUE;
      if (accentInput.value !== accent) accentInput.value = accent;
      if (document.activeElement !== locations) locations.value = snap.prefs.locations.join("\n");
      syncRows(snap);
      syncAppCommands(snap, ctx);
      void renderKeys(snap);
    },
    shown() {
      showSection(takeSection());
      ai.refresh();
      void syncScale().then(showScale);
      if (capturing) return finishCapture();
      void renderKeys(ctx.snap);
    },
  };
}
