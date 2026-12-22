import { ANDROID } from "./platform";

const PAD = 4;
const SEARCH_FROM = 15;

export function mountSelectMenus(): void {
  if (ANDROID) return;
  const search = document.createElement("input");
  search.className = "pick-find";
  search.type = "search";
  search.placeholder = "Find";
  search.autocomplete = "off";
  search.spellcheck = false;
  search.setAttribute("aria-label", "Find a choice");
  const list = document.createElement("div");
  list.className = "pick-list";
  list.setAttribute("role", "listbox");
  const pop = document.createElement("div");
  pop.className = "mb-menu pick-pop";
  pop.tabIndex = -1;
  pop.hidden = true;
  pop.append(search, list);
  let owner: HTMLSelectElement | null = null;
  let picked = 0;

  const items = (): HTMLButtonElement[] => [...list.querySelectorAll<HTMLButtonElement>(".pick-item")];
  const takes = (t: EventTarget | null): HTMLSelectElement | null => {
    const s = t instanceof HTMLOptionElement ? t.closest("select") : t;
    return s instanceof HTMLSelectElement && !s.disabled && !s.multiple && s.size < 2 ? s : null;
  };
  const mark = (): void => items().forEach((n, i) => n.classList.toggle("is-picked", i === picked));
  const close = (back: boolean): void => {
    const select = owner;
    if (!select) return;
    owner = null;
    pop.hidden = true;
    select.removeAttribute("aria-expanded");
    if (back) select.focus({ preventScroll: true });
  };
  const fill = (select: HTMLSelectElement): void => {
    const want = search.value.trim().toLowerCase();
    list.replaceChildren(...[...select.options].filter((o) => !want || o.text.toLowerCase().includes(want)).map((o) => {
      const row = document.createElement("button");
      row.type = "button";
      row.className = "mb-item pick-item";
      row.tabIndex = -1;
      row.disabled = o.disabled;
      row.setAttribute("role", "option");
      row.setAttribute("aria-selected", String(o === select.selectedOptions[0]));
      const tick = document.createElement("span");
      tick.className = "pick-tick";
      tick.setAttribute("aria-hidden", "true");
      const label = document.createElement("span");
      label.textContent = o.text;
      row.append(tick, label);
      row.addEventListener("click", () => {
        close(true);
        if (select.value === o.value) return;
        select.value = o.value;
        select.dispatchEvent(new Event("input", { bubbles: true }));
        select.dispatchEvent(new Event("change", { bubbles: true }));
      });
      return row;
    }));
    picked = want ? 0 : Math.max(0, items().findIndex((n) => n.getAttribute("aria-selected") === "true"));
    mark();
  };
  const open = (select: HTMLSelectElement): void => {
    close(false);
    owner = select;
    const host = select.closest("dialog[open]") ?? document.body;
    if (pop.parentElement !== host) host.append(pop);
    search.value = "";
    search.hidden = select.options.length <= SEARCH_FROM;
    list.setAttribute("aria-label", select.getAttribute("aria-label") ?? select.labels[0]?.textContent ?? "Choices");
    pop.style.visibility = "hidden";
    pop.hidden = false;
    fill(select);
    const r = select.getBoundingClientRect();
    pop.style.minWidth = `${Math.round(r.width)}px`;
    const below = r.bottom + PAD;
    const top = below + pop.offsetHeight <= window.innerHeight - PAD ? below : Math.max(PAD, r.top - PAD - pop.offsetHeight);
    const left = Math.max(PAD, Math.min(r.left, window.innerWidth - pop.offsetWidth - PAD));
    const box = host instanceof HTMLDialogElement && getComputedStyle(host).translate !== "none" ? host.getBoundingClientRect() : { left: 0, top: 0 };
    pop.style.left = `${Math.round(left - box.left)}px`;
    pop.style.top = `${Math.round(top - box.top)}px`;
    pop.style.visibility = "";
    select.setAttribute("aria-expanded", "true");
    items()[picked]?.scrollIntoView({ block: "nearest" });
    (search.hidden ? pop : search).focus({ preventScroll: true });
  };

  document.addEventListener("mousedown", (e) => {
    const select = e.button === 0 ? takes(e.target) : null;
    if (select) {
      e.preventDefault();
      if (owner === select) {
        close(true);
        return;
      }
      select.focus({ preventScroll: true });
      open(select);
      return;
    }
    if (owner && !pop.contains(e.target as Node)) close(false);
  }, true);
  document.addEventListener("keydown", (e) => {
    const select = owner ? null : takes(e.target);
    if (!select || e.ctrlKey || e.metaKey || !["Enter", " ", "ArrowDown", "ArrowUp"].includes(e.key)) return;
    e.preventDefault();
    e.stopPropagation();
    open(select);
  }, true);
  pop.addEventListener("keydown", (e) => {
    const all = items();
    const step = (n: number): void => {
      if (!all.length) return;
      picked = (n + all.length) % all.length;
      mark();
      all[picked].scrollIntoView({ block: "nearest" });
    };
    e.stopPropagation();
    if (e.key === "Escape" || e.key === "Tab") close(true);
    else if (e.key === "ArrowDown") step(picked + 1);
    else if (e.key === "ArrowUp") step(picked - 1);
    else if (e.key === "Home" && search.hidden) step(0);
    else if (e.key === "End" && search.hidden) step(all.length - 1);
    else if (e.key === "Enter" || (e.key === " " && search.hidden)) all[picked]?.click();
    else if (search.hidden && e.key.length === 1 && !e.ctrlKey && !e.metaKey && !e.altKey) {
      const hit = all.findIndex((_, i) => (all[(picked + 1 + i) % all.length].textContent ?? "").trim().toLowerCase().startsWith(e.key.toLowerCase()));
      if (hit >= 0) step(picked + 1 + hit);
    } else return;
    e.preventDefault();
  });
  list.addEventListener("pointermove", (e) => {
    const at = items().indexOf((e.target as Element).closest(".pick-item") as HTMLButtonElement);
    if (at < 0 || at === picked) return;
    picked = at;
    mark();
  });
  search.addEventListener("input", () => {
    if (owner) fill(owner);
  });
  window.addEventListener("resize", () => close(false));
  window.addEventListener("blur", () => close(false));
  window.addEventListener("scroll", (e) => {
    if (owner && !(e.target instanceof Node && pop.contains(e.target))) close(false);
  }, true);
}
