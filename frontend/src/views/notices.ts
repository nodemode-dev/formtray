import { call } from "../bridge";
import { el } from "../ui";

export const NOTICES_FILE = "THIRD-PARTY-NOTICES.txt";
const PREVIEW_TEXT = `The browser preview has no notices file. The app carries ${NOTICES_FILE} beside it, and the source code has it at the top of the repository.`;

/** Settings > About: the licence texts of the third-party software in FormTray, read when first opened. */
export function noticesPanel(): HTMLDetailsElement {
  const panel = el("details", "pf-notices");
  const summary = el("summary", "pf-notices-title", "Third-party notices");
  const text = el("pre", "pf-notices-text");
  text.translate = false;
  panel.append(summary, el("p", "pf-hint", `The licences of the open source software FormTray is built with. The same text is in ${NOTICES_FILE} beside the app.`), text);
  let loaded = false;
  panel.addEventListener("toggle", () => {
    if (!panel.open || loaded) return;
    loaded = true;
    text.textContent = "Loading...";
    call<string | undefined>("notices")
      .then((body) => {
        text.textContent = body ?? PREVIEW_TEXT;
      })
      .catch((err) => {
        loaded = false;
        text.textContent = String(err);
      });
  });
  return panel;
}
