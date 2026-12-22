import { el } from "./ui";

const SVG = "http://www.w3.org/2000/svg";
const RAIL_KEY = "formtray.prefsRailCollapsed";
const SPY_MUTE = 700;
const FOLD = "M11 6l-6 6 6 6M19 6l-6 6 6 6";
const ICONS: Record<string, string> = {
  general: "M5 7h9M18 7h1M5 12h1M10 12h9M5 17h7M16 17h3M14 5v4M6 10v4M12 15v4",
  appearance: "M12 3.500a8.500 8.500 0 1 0 0 17zM12 3.500a8.500 8.500 0 0 1 0 17",
  model: "M12 4l1.800 5.200L19 11l-5.200 1.800L12 18l-1.800-5.200L5 11l5.200-1.800z",
  agents: "M5 8h14v10H5zM12 5v3M9.500 13h.01M14.500 13h.01",
  assistant: "M4 5h16v11H9l-5 4z",
  demos: "M3.500 5h17v14h-17zM10 9l5 3-5 3z",
  apps: "M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z",
  where: "M3.500 6h6l2 2.500h9V18.500h-17z",
  hotkeys: "M3.500 7h17v10h-17zM7 10.500h.01M10.500 10.500h.01M14 10.500h.01M17 10.500h.01M8 14h8",
  about: "M12 3.500a8.500 8.500 0 1 0 0 17 8.500 8.500 0 0 0 0-17zM12 11v5M12 8h.01",
};

function glyph(path: string): SVGSVGElement {
  const svg = document.createElementNS(SVG, "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("aria-hidden", "true");
  const p = document.createElementNS(SVG, "path");
  p.setAttribute("d", path);
  svg.append(p);
  return svg;
}

/** Settings' two panels: the floating rail of sections, the sections' panel, and the wire from the chosen tab to it. */
export function settingsPair(body: HTMLElement): { root: HTMLElement; show: (id: string, smooth?: boolean) => void } {
  const root = el("div", "pf-pair");
  const nav = el("nav", "pf-nav");
  nav.setAttribute("role", "tablist");
  nav.setAttribute("aria-orientation", "vertical");
  nav.setAttribute("aria-label", "Settings sections");
  const fold = el("button", "pf-fold");
  fold.type = "button";
  fold.append(glyph(FOLD));
  const rail = el("div", "pf-rail");
  rail.append(nav, fold);
  const panel = el("div", "pf-panel");
  const head = el("div", "pf-panel-head");
  const wire = document.createElementNS(SVG, "svg");
  wire.setAttribute("class", "pf-wire");
  wire.setAttribute("aria-hidden", "true");
  const shade = document.createElementNS(SVG, "path");
  shade.setAttribute("class", "pf-wire-shade");
  const line = document.createElementNS(SVG, "path");
  line.setAttribute("class", "pf-wire-line");
  wire.append(shade, line);
  const port = el("span", "pf-port");
  port.setAttribute("aria-hidden", "true");
  panel.append(head, body, wire, port);
  root.append(rail, panel);

  const parts = new Map<string, { tab: HTMLButtonElement; card: HTMLElement; title: string }>();
  for (const card of body.querySelectorAll<HTMLElement>(":scope > .pf-section")) {
    const id = card.id.replace(/^pf-/, "");
    const title = card.querySelector(".pf-h")?.textContent ?? id;
    const tab = el("button", "pf-tab");
    tab.type = "button";
    tab.title = title;
    tab.tabIndex = -1;
    tab.hidden = card.hidden;
    tab.setAttribute("role", "tab");
    tab.setAttribute("aria-selected", "false");
    tab.setAttribute("aria-controls", card.id);
    tab.append(glyph(ICONS[id] ?? ICONS.general), el("span", "pf-tab-label", title));
    tab.addEventListener("click", () => show(id, true));
    nav.append(tab);
    parts.set(id, { tab, card, title });
  }

  let current = "";
  let muted = 0;
  let wireFrame = 0;
  let spyFrame = 0;
  let wireD = "";
  let portY = NaN;

  function draw(): void {
    const tab = parts.get(current)?.tab;
    const P = panel.getBoundingClientRect();
    if (!tab || !P.width) return;
    const N = nav.getBoundingClientRect();
    let T = tab.getBoundingClientRect();
    if (T.top < N.top || T.bottom > N.bottom) {
      nav.scrollTop += T.top < N.top ? T.top - N.top - 6 : T.bottom - N.bottom + 6;
      T = tab.getBoundingClientRect();
    }
    const toY = Math.round(head.getBoundingClientRect().bottom - P.top);
    const fromX = Math.round(T.right - P.left);
    const fromY = Math.round(T.top - P.top + T.height / 2);
    const edge = rail.getBoundingClientRect().right - P.left;
    const trunk = Math.round(edge - edge * 0.45);
    const dy = toY - fromY;
    const r = 10;
    const dir = dy > 0 ? 1 : -1;
    const d = Math.abs(dy) < 2 * r
      ? `M ${fromX} ${fromY} H ${trunk} V ${toY} H -7`
      : `M ${fromX} ${fromY} H ${trunk - r} a ${r} ${r} 0 0 ${dir > 0 ? 1 : 0} ${r} ${dir * r} V ${toY - dir * r} a ${r} ${r} 0 0 ${dir > 0 ? 0 : 1} ${r} ${dir * r} H -7`;
    if (d !== wireD) {
      wireD = d;
      shade.setAttribute("d", d);
      line.setAttribute("d", d);
    }
    if (toY !== portY) {
      portY = toY;
      port.style.transform = `translateY(${toY}px)`;
    }
  }

  function redraw(): void {
    if (wireFrame) return;
    wireFrame = requestAnimationFrame(() => {
      wireFrame = 0;
      draw();
    });
  }

  function mark(id: string): void {
    if (current === id) return;
    current = id;
    for (const [key, p] of parts) {
      const on = key === id;
      p.tab.classList.toggle("is-active", on);
      p.tab.setAttribute("aria-selected", String(on));
      p.tab.tabIndex = on ? 0 : -1;
      p.card.classList.toggle("is-current", on);
      if (on) head.textContent = p.title;
    }
    redraw();
  }

  const shown = () => [...parts].filter(([, p]) => !p.card.hidden);

  function show(id: string, smooth = false): void {
    const p = parts.get(id);
    if (!p || p.card.hidden) return;
    mark(id);
    muted = performance.now() + SPY_MUTE;
    const top = p.card.getBoundingClientRect().top - body.getBoundingClientRect().top + body.scrollTop - 12;
    body.scrollTo({ top, behavior: smooth && !matchMedia("(prefers-reduced-motion: reduce)").matches ? "smooth" : "auto" });
  }

  function spy(): void {
    if (spyFrame) return;
    spyFrame = requestAnimationFrame(() => {
      spyFrame = 0;
      const all = shown();
      if (!all.length || !body.clientHeight || performance.now() < muted) return;
      const edge = body.getBoundingClientRect().top + 24;
      let best = all[0][0];
      if (body.scrollHeight > body.clientHeight + 4 && body.scrollTop + body.clientHeight >= body.scrollHeight - 2) best = all[all.length - 1][0];
      else for (const [key, p] of all) if (p.card.getBoundingClientRect().top <= edge) best = key;
      mark(best);
    });
  }

  let small = false;
  const paint = () => {
    root.classList.toggle("is-rail-collapsed", small);
    const say = small ? "Expand tabs" : "Collapse tabs";
    fold.title = say;
    fold.setAttribute("aria-label", say);
    fold.setAttribute("aria-expanded", String(!small));
  };
  try {
    small = localStorage.getItem(RAIL_KEY) === "1";
  } catch {
    small = false;
  }
  paint();
  fold.addEventListener("click", () => {
    small = !small;
    paint();
    redraw();
    try {
      localStorage.setItem(RAIL_KEY, small ? "1" : "0");
    } catch {
      return;
    }
  });
  nav.addEventListener("keydown", (e) => {
    const all = shown();
    const at = all.findIndex(([, p]) => p.tab === document.activeElement);
    const to = e.key === "ArrowDown" ? at + 1 : e.key === "ArrowUp" ? at - 1 + all.length : e.key === "Home" ? 0 : e.key === "End" ? all.length - 1 : -1;
    if (at < 0 || to < 0 || e.ctrlKey || e.metaKey || e.altKey) return;
    e.preventDefault();
    const [id, p] = all[to % all.length];
    show(id, true);
    p.tab.focus({ preventScroll: true });
  });
  nav.addEventListener("scroll", redraw, { passive: true });
  body.addEventListener("scroll", spy, { passive: true });
  new ResizeObserver(redraw).observe(root);
  new MutationObserver(() => {
    for (const p of parts.values()) if (p.tab.hidden !== p.card.hidden) p.tab.hidden = p.card.hidden;
    redraw();
  }).observe(body, { subtree: true, attributes: true, attributeFilter: ["hidden"] });
  mark(shown()[0]?.[0] ?? "general");
  return { root, show };
}
