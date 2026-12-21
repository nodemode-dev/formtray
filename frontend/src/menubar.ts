import { enabled, inMenu, MENUS, onCommandsChange, run, shortcutText } from "./commands";
import { MAC } from "./platform";
import { el } from "./ui";

const EDGE = 4;

/** The menu row: every top-level menu of the command list, each opening its items under its heading. */
export function menuBar(): HTMLElement {
  const bar = el("nav", "mb");
  bar.setAttribute("aria-label", "Menus");
  bar.setAttribute("role", "menubar");
  const heads = new Map<string, HTMLButtonElement>();
  let open: { name: string; pop: HTMLElement; list: HTMLElement } | null = null;
  let back: HTMLElement | null = null;
  let lone = false;

  const shown = () => MENUS.filter((n) => heads.get(n)?.hidden === false);

  function close() {
    if (!open) return;
    heads.get(open.name)?.setAttribute("aria-expanded", "false");
    open.pop.remove();
    open = null;
  }

  function show(name: string) {
    close();
    const head = heads.get(name);
    if (!head) return;
    const pop = el("div", "mb-menu");
    const list = el("div", "mb-list");
    list.setAttribute("role", "menu");
    list.setAttribute("aria-label", name);
    for (const c of inMenu(name)) {
      if (c.separatorBefore && list.childElementCount) list.append(el("div", "mb-sep"));
      const item = el("button", "mb-item");
      item.type = "button";
      item.setAttribute("role", "menuitem");
      item.disabled = !enabled(c);
      item.append(el("span", "mb-label", c.label), el("span", "mb-key", shortcutText(c.shortcut)));
      item.addEventListener("click", () => {
        close();
        void run(c.id);
      });
      list.append(item);
    }
    const more = el("div", "mb-more");
    more.setAttribute("aria-hidden", "true");
    more.append(el("span"));
    pop.append(list, more);
    document.body.append(pop);
    const box = head.getBoundingClientRect();
    pop.style.left = `${Math.max(EDGE, Math.min(box.left, window.innerWidth - pop.offsetWidth - EDGE))}px`;
    pop.style.top = `${box.bottom + EDGE}px`;
    pop.style.maxHeight = `${Math.min(window.innerHeight * 0.75, window.innerHeight - box.bottom - EDGE * 2)}px`;
    const left = () => pop.classList.toggle("has-more", list.scrollHeight - list.scrollTop - list.clientHeight > 2);
    list.addEventListener("scroll", left, { passive: true });
    left();
    head.setAttribute("aria-expanded", "true");
    open = { name, pop, list };
    (list.querySelector("button:not(:disabled)") as HTMLButtonElement | null)?.focus({ preventScroll: true });
  }

  function sync() {
    for (const name of MENUS) {
      const has = inMenu(name).length > 0;
      let head = heads.get(name);
      if (!head && has) {
        head = el("button", "mb-head", name);
        head.type = "button";
        head.setAttribute("aria-haspopup", "menu");
        head.setAttribute("aria-expanded", "false");
        const which = name;
        head.addEventListener("click", () => (open?.name === which ? close() : show(which)));
        head.addEventListener("pointerenter", () => {
          if (open && open.name !== which) show(which);
        });
        heads.set(name, head);
        const after = MENUS.slice(MENUS.indexOf(name) + 1).map((n) => heads.get(n)).find((h) => h?.isConnected);
        if (after) after.before(head);
        else bar.append(head);
      }
      if (head) head.hidden = !has;
    }
  }

  function reach(name: string | undefined) {
    if (!name) return;
    const from = document.activeElement;
    if (from instanceof HTMLElement && from !== document.body && !bar.contains(from)) back = from;
    show(name);
  }

  function leave() {
    if (back?.isConnected) back.focus({ preventScroll: true });
    else (document.activeElement as HTMLElement | null)?.blur();
    back = null;
  }

  function mnemonics(on: boolean) {
    document.documentElement.classList.toggle("is-menu-mnemonics", on);
  }

  sync();
  onCommandsChange(sync);
  document.addEventListener("pointerdown", (e) => {
    lone = false;
    if (open && !open.pop.contains(e.target as Node) && !bar.contains(e.target as Node)) close();
  });
  window.addEventListener("keydown", (e) => {
    if (document.querySelector(".is-capturing")) return;
    if (e.key === "Alt") {
      lone = !MAC && !e.repeat && !open && !e.ctrlKey && !e.metaKey && !e.shiftKey;
      mnemonics(lone);
      return;
    }
    lone = false;
    const names = shown();
    if (!open) {
      if (e.ctrlKey || e.metaKey || e.shiftKey) return;
      const at = names.findIndex((n) => heads.get(n) === document.activeElement);
      const letter = e.altKey && !MAC && /^Key[A-Z]$/.test(e.code) ? names.find((n) => n[0] === e.code[3]) : undefined;
      if (e.key === "F10" && !e.altKey) reach(names[0]);
      else if (letter) reach(letter);
      else if (at < 0 || e.altKey) return;
      else if (e.key === "ArrowRight" || e.key === "ArrowLeft") heads.get(names[(at + (e.key === "ArrowRight" ? 1 : names.length - 1)) % names.length])?.focus();
      else if (e.key === "ArrowDown" || e.key === "ArrowUp") show(names[at]);
      else if (e.key === "Escape") leave();
      else return;
    } else {
      const name = open.name as (typeof MENUS)[number];
      const items = [...open.list.querySelectorAll<HTMLButtonElement>("button:not(:disabled)")];
      const at = items.indexOf(document.activeElement as HTMLButtonElement);
      if (e.key === "Escape" || e.key === "Tab") {
        close();
        heads.get(name)?.focus();
      } else if (e.key === "ArrowRight" || e.key === "ArrowLeft") show(names[(names.indexOf(name) + (e.key === "ArrowRight" ? 1 : names.length - 1)) % names.length]);
      else if (e.key === "ArrowDown") items[(at + 1) % items.length]?.focus();
      else if (e.key === "ArrowUp") items[at > 0 ? at - 1 : items.length - 1]?.focus();
      else if (e.key === "Home") items[0]?.focus();
      else if (e.key === "End") items[items.length - 1]?.focus();
      else if (e.key.length === 1 && /\S/.test(e.key) && !e.ctrlKey && !e.metaKey && !e.altKey) {
        items.map((_, i) => items[(at + 1 + i) % items.length]).find((i) => (i.textContent ?? "").toLowerCase().startsWith(e.key.toLowerCase()))?.focus();
      } else return;
    }
    e.preventDefault();
    e.stopImmediatePropagation();
  }, true);
  window.addEventListener("keyup", (e) => {
    if (e.key !== "Alt") return;
    mnemonics(false);
    if (!lone || open) return;
    lone = false;
    e.preventDefault();
    const from = document.activeElement;
    back = from instanceof HTMLElement && from !== document.body ? from : null;
    heads.get(shown()[0] ?? "")?.focus();
  });
  window.addEventListener("blur", () => {
    lone = false;
    mnemonics(false);
    close();
  });
  window.addEventListener("resize", close);
  bar.addEventListener("scroll", close, { passive: true });
  return bar;
}
