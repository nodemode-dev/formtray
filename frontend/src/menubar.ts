import { enabled, inMenu, MENUS, onCommandsChange, run, shortcutText } from "./commands";
import { el } from "./ui";

/** The menu row: every top-level menu of the command list, each opening its items under its heading. */
export function menuBar(): HTMLElement {
  const bar = el("nav", "mb");
  bar.setAttribute("aria-label", "Menus");
  bar.setAttribute("role", "menubar");
  const heads = new Map<string, HTMLButtonElement>();
  let open: { name: string; list: HTMLElement } | null = null;

  function close() {
    if (!open) return;
    heads.get(open.name)?.setAttribute("aria-expanded", "false");
    open.list.remove();
    open = null;
  }

  function show(name: string) {
    close();
    const head = heads.get(name);
    if (!head) return;
    const list = el("div", "mb-menu");
    list.setAttribute("role", "menu");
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
    const box = head.getBoundingClientRect();
    list.style.left = `${Math.max(4, Math.min(box.left, window.innerWidth - 260))}px`;
    list.style.top = `${box.bottom + 4}px`;
    document.body.append(list);
    head.setAttribute("aria-expanded", "true");
    open = { name, list };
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

  sync();
  onCommandsChange(sync);
  document.addEventListener("pointerdown", (e) => {
    if (open && !open.list.contains(e.target as Node) && !bar.contains(e.target as Node)) close();
  });
  window.addEventListener("keydown", (e) => {
    if (!open) return;
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopImmediatePropagation();
      const name = open.name;
      close();
      heads.get(name)?.focus();
    } else if (e.key === "ArrowRight" || e.key === "ArrowLeft") {
      const shown = MENUS.filter((n) => heads.get(n) && !heads.get(n)!.hidden);
      const at = shown.indexOf(open.name as (typeof MENUS)[number]);
      const next = shown[(at + (e.key === "ArrowRight" ? 1 : shown.length - 1)) % shown.length];
      e.preventDefault();
      show(next);
    } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      const items = [...open.list.querySelectorAll<HTMLButtonElement>("button:not(:disabled)")];
      const at = items.indexOf(document.activeElement as HTMLButtonElement);
      const next = items[(at + (e.key === "ArrowDown" ? 1 : items.length - 1) + items.length) % items.length];
      e.preventDefault();
      next?.focus();
    }
  }, true);
  window.addEventListener("blur", close);
  window.addEventListener("resize", close);
  bar.addEventListener("scroll", close, { passive: true });
  return bar;
}
