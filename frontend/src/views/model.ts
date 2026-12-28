import { engine, native } from "../bridge";
import { commands, enabled, run, toolName } from "../commands";
import { ANDROID } from "../platform";
import { el } from "../ui";
import type { Ctx } from "./types";

type ProviderRow = { id: string; kind: "preset" | "custom"; name: string; base_url: string; model: string; key: boolean | null; key_end?: string; key_error: string | null; editable_url: boolean };
type ProviderState = { active: string; list: ProviderRow[]; assistant: { enabled: boolean }; keys: { store: string; backend: string } | null };
type Model = { id: string; name: string; anthropic: boolean };
type Message = { role: "user" | "assistant" | "tool"; content: string; tool_calls?: { id: string; function: { name: string; arguments: string } }[]; tool_call_id?: string };
type AgentRow = { id: string; label: string; found: boolean; program?: string | null; hint: string; how: string };

const ROUNDS = 6;

function setText(node: Element, text: string): void {
  if (node.textContent !== text) node.textContent = text;
}

function failure(e: unknown): string {
  return String((e as Error)?.message ?? e);
}

export interface ModelSections {
  model: Node[];
  agents: Node[];
  assistant: Node[];
  onAssistant(show: (on: boolean) => void): void;
  refresh(): void;
}

/** Settings: Language model (C2), Agents (C3) and the Assistant, which runs FormTray's own commands as tool calls. */
export function modelSections(ctx: Ctx, field: (label: string, control: HTMLElement, hint?: string) => HTMLElement): ModelSections {
  let state: ProviderState | null = null;
  let anthropic = new Map<string, boolean>();
  let history: Message[] = [];
  let assistantShown: (on: boolean) => void = () => undefined;

  const pick = el("select", "pf-select");
  pick.setAttribute("aria-label", "Provider");
  const url = el("input", "pf-input");
  url.type = "url";
  url.setAttribute("aria-label", "Address");
  const model = el("input", "pf-input");
  model.setAttribute("aria-label", "Model");
  model.placeholder = "Type a model, or list them";
  const models = el("datalist");
  models.id = "pf-models";
  model.setAttribute("list", models.id);
  const list = el("button", "btn", "List models");
  list.type = "button";
  const save = el("button", "btn", "Save");
  save.type = "button";
  const modelControl = el("span", "pf-inline");
  modelControl.append(model, models, list, save);

  const key = el("input", "pf-input");
  key.type = "password";
  key.autocomplete = "off";
  key.setAttribute("aria-label", "Key");
  key.placeholder = "Paste a key";
  const keySave = el("button", "btn", "Keep key");
  keySave.type = "button";
  const keyRemove = el("button", "pf-reset", "Remove key");
  keyRemove.type = "button";
  const keyControl = el("span", "pf-inline");
  keyControl.append(key, keySave, keyRemove);
  const keyState = el("p", "pf-hint");

  const own = el("details", "pf-own");
  const ownName = el("input", "pf-input");
  ownName.placeholder = "Name";
  ownName.setAttribute("aria-label", "Name");
  const ownUrl = el("input", "pf-input");
  ownUrl.type = "url";
  ownUrl.placeholder = "https://example.com/v1";
  ownUrl.setAttribute("aria-label", "Address");
  const ownModel = el("input", "pf-input");
  ownModel.placeholder = "Model";
  ownModel.setAttribute("aria-label", "Model");
  const ownKey = el("input", "pf-input");
  ownKey.type = "password";
  ownKey.autocomplete = "off";
  ownKey.placeholder = "Key, if it needs one";
  ownKey.setAttribute("aria-label", "Key");
  const ownAdd = el("button", "btn", "Add and use");
  ownAdd.type = "button";
  const ownRemove = el("button", "pf-reset", "Remove this provider");
  ownRemove.type = "button";
  const ownGrid = el("div", "pf-own-grid");
  ownGrid.append(ownName, ownUrl, ownModel, ownKey, ownAdd);
  own.append(el("summary", "pf-notices-title", "Your own OpenAI-compatible provider"), ownGrid);

  const assistantSwitch = el("input", "switch");
  assistantSwitch.type = "checkbox";
  assistantSwitch.setAttribute("aria-label", "Assistant");

  const agentList = el("div", "pf-agents");
  const missingHead = el("h3", "pf-subhead", "Not found");
  const missingList = el("div", "pf-agents");
  const agentNote = el("p", "pf-hint");
  const agentRows = new Map<string, { row: HTMLElement; status: HTMLElement; button: HTMLButtonElement }>();

  const log = el("ol", "pf-chat");
  log.setAttribute("aria-live", "polite");
  const ask = el("input", "pf-input");
  ask.placeholder = "Ask FormTray, for example: open FormVis";
  ask.setAttribute("aria-label", "Ask the assistant");
  const send = el("button", "btn", "Send");
  send.type = "button";
  const clear = el("button", "pf-reset", "Clear");
  clear.type = "button";
  const askRow = el("span", "pf-inline");
  askRow.append(ask, send, clear);

  const current = (): ProviderRow | undefined => state?.list.find((p) => p.id === pick.value);

  function showRow() {
    const p = current();
    if (!p) return;
    if (document.activeElement !== url) url.value = p.base_url;
    url.readOnly = !p.editable_url;
    if (document.activeElement !== model) model.value = p.model;
    const where = state?.keys?.store === "system" ? "in the system keychain" : ANDROID ? "in an encrypted file sealed by the Android Keystore" : "in an encrypted file only you can read";
    const text = p.key_error ? `The key cannot be read: ${p.key_error}` : p.key === null ? "No key needed." : p.key ? `A key${p.key_end ? ` ending ${p.key_end}` : ""} is kept ${where}. It is sent only to ${p.base_url}.` : "No key yet.";
    setText(keyState, text);
    keyState.classList.toggle("pf-warn", Boolean(p.key_error));
    key.disabled = keySave.disabled = p.key === null;
    keyRemove.disabled = !p.key;
    ownRemove.hidden = p.kind !== "custom";
  }

  function show(s: ProviderState) {
    state = s;
    const wanted = new Set(s.list.map((p) => p.id));
    for (const o of Array.from(pick.options)) if (!wanted.has(o.value)) o.remove();
    s.list.forEach((p, i) => {
      let o = Array.from(pick.options).find((x) => x.value === p.id);
      if (!o) {
        o = el("option");
        o.value = p.id;
        pick.add(o, i);
      }
      setText(o, p.kind === "custom" ? `${p.name} (your own)` : p.name);
    });
    if (pick.value !== s.active) pick.value = s.active;
    if (assistantSwitch.checked !== s.assistant.enabled) assistantSwitch.checked = s.assistant.enabled;
    assistantShown(s.assistant.enabled);
    showRow();
  }

  async function act(cmd: string, args: Record<string, unknown>, done: string): Promise<boolean> {
    try {
      show(await engine<ProviderState>(cmd, args));
      if (done) ctx.toast(done);
      return true;
    } catch (e) {
      ctx.toast(`Could not change the provider: ${failure(e)}`);
      return false;
    }
  }

  pick.addEventListener("change", () => void act("provider_use", { id: pick.value }, `${current()?.name ?? pick.value} is the provider from now on.`));
  save.addEventListener("click", () => {
    const p = current();
    if (p) void act("provider_save", { provider: { id: p.id, name: p.name, base_url: url.value, model: model.value } }, `Saved ${p.name}${model.value.trim() ? ` with ${model.value.trim()}` : ""}.`);
  });
  url.addEventListener("change", () => save.click());
  list.addEventListener("click", async () => {
    const p = current();
    if (!p) return;
    list.disabled = true;
    try {
      const found = await engine<{ models: Model[] }>("provider_models", { id: p.id });
      anthropic = new Map(found.models.map((m) => [m.id, m.anthropic]));
      models.replaceChildren(
        ...found.models.map((m) => {
          const o = el("option");
          o.value = m.id;
          if (m.name !== m.id) o.label = m.name;
          return o;
        }),
      );
      ctx.toast(`${p.name} offers ${found.models.length} models; type or pick one in Model, then Save.`);
    } catch (e) {
      ctx.toast(`Could not read ${p.name}'s models: ${failure(e)}`);
    } finally {
      list.disabled = false;
    }
  });
  keySave.addEventListener("click", () => {
    const p = current();
    if (!p || !key.value.trim()) return;
    const value = key.value;
    key.value = "";
    void act("provider_key", { id: p.id, value }, `Kept the key for ${p.name}.`);
  });
  keyRemove.addEventListener("click", () => {
    const p = current();
    if (p) void act("provider_key", { id: p.id, value: null }, `Removed the key for ${p.name}.`);
  });
  ownAdd.addEventListener("click", async () => {
    ownAdd.disabled = true;
    const name = ownName.value.trim();
    const ok = await act("provider_save", { provider: { name, base_url: ownUrl.value, model: ownModel.value } }, "");
    const made = ok ? [...(state?.list ?? [])].reverse().find((p) => p.kind === "custom" && p.name === name) : undefined;
    if (made) {
      await act("provider_use", { id: made.id }, "");
      if (ownKey.value) await act("provider_key", { id: made.id, value: ownKey.value }, "");
      ctx.toast(`Added ${made.name} and chose it.`);
      ownName.value = ownUrl.value = ownModel.value = ownKey.value = "";
    }
    ownAdd.disabled = false;
  });
  ownRemove.addEventListener("click", () => {
    const p = current();
    if (p?.kind === "custom") void act("provider_remove", { id: p.id }, `Removed ${p.name} and its key.`);
  });
  assistantSwitch.addEventListener("change", () => {
    const on = assistantSwitch.checked;
    void act("assistant_set", { on }, on ? "The assistant is on. It acts only through FormTray's own menu commands." : "The assistant is off.");
  });

  function agentRow(a: AgentRow) {
    let r = agentRows.get(a.id);
    if (!r) {
      const row = el("div", "pf-agent");
      const status = el("span", "pf-where");
      const name = el("span", "pf-app-name");
      name.append(el("strong", "", a.label), status);
      const button = el("button", "btn");
      button.type = "button";
      const id = a.id;
      button.addEventListener("click", () => startAgent(id));
      row.append(name, button);
      r = { row, status, button };
      agentRows.set(a.id, r);
    }
    const how = a.how;
    setText(r.status, a.found ? (how === "providers" ? (a.id === "ollama" ? "Found. Choose Ollama under Language model." : "Every preset and your own, under Language model.") : how === "termux" ? "Found in Termux" : (a.program ?? "Found")) : a.hint);
    setText(r.button, how === "providers" ? "Choose" : how === "setup" ? "Check again" : "Start");
    r.button.hidden = !a.found && how !== "setup";
    const home = a.found || how === "setup" ? agentList : missingList;
    if (r.row.parentElement !== home) home.append(r.row);
    return r;
  }

  async function startAgent(id: string) {
    const row = agentRows.get(id);
    const label = row?.row.querySelector("strong")?.textContent ?? id;
    if (id === "termux") return refreshAgents();
    try {
      const done = await engine<{ done: string }>("agent_start", { id });
      if (done.done === "providers") {
        if (id === "ollama") {
          pick.value = "ollama";
          pick.dispatchEvent(new Event("change"));
        }
        pick.scrollIntoView({ block: "center", behavior: "smooth" });
        pick.focus({ preventScroll: true });
      } else {
        ctx.toast(done.done === "termux" ? `${label} is open in Termux.` : done.done === "terminal" ? `${label} is open in a terminal.` : `${label} is open.`);
      }
    } catch (e) {
      ctx.toast(`Could not start ${label}: ${failure(e)}`);
    }
  }

  async function refreshAgents() {
    try {
      const rows = await engine<AgentRow[]>("agents");
      const seen = new Set(rows.map((a) => a.id));
      for (const [id, r] of agentRows) {
        if (seen.has(id)) continue;
        r.row.remove();
        agentRows.delete(id);
      }
      for (const a of rows) agentRow(a);
      for (const a of rows) {
        const r = agentRows.get(a.id)!;
        r.row.parentElement?.append(r.row);
      }
      missingHead.hidden = missingList.childElementCount === 0;
      setText(agentNote, ANDROID ? "On Android, command line agents run in Termux, and only the ones Termux reports are listed. Ollama is reached by its address." : "Agents start in a terminal in your home folder. FormTray does not install them; each line under Not found says how.");
    } catch (e) {
      setText(agentNote, failure(e));
    }
  }

  function line(who: string, text: string, fail = false) {
    const li = el("li", `pf-chat-row${fail ? " is-fail" : ""}`);
    li.append(el("span", "pf-chat-who", who), el("span", "pf-chat-text", text));
    log.append(li);
    li.scrollIntoView({ block: "nearest" });
  }

  const tools = (): Record<string, unknown>[] =>
    commands
      .filter((c) => c.assistant !== false && enabled(c))
      .map((c) => ({ name: toolName(c.id), description: `${c.label} (${c.menu} menu)`, parameters: { type: "object", properties: {} } }));

  async function converse(text: string) {
    history.push({ role: "user", content: text });
    const flag = anthropic.get(current()?.model ?? "") ?? false;
    for (let round = 0; round < ROUNDS; round += 1) {
      const reply = await engine<Message>("assistant_send", { messages: history, tools: tools(), anthropic: flag });
      history.push(reply);
      if (reply.content) line("Assistant", reply.content);
      const asked = reply.tool_calls ?? [];
      if (!asked.length) return;
      for (const t of asked) {
        const c = commands.find((x) => toolName(x.id) === t.function.name && x.assistant !== false);
        const ran = c ? await run(c.id) : false;
        line("Ran", c ? `${c.menu}: ${c.label}${ran ? "" : " (not available now)"}` : t.function.name, !ran);
        history.push({ role: "tool", tool_call_id: t.id, content: ran ? "done" : "not available now" });
      }
    }
    line("Assistant", "Stopped after six steps; ask again to go on.");
  }

  function submit() {
    const text = ask.value.trim();
    if (!text) return;
    ask.value = "";
    send.disabled = true;
    line("You", text);
    void converse(text)
      .catch((e) => line("Assistant", failure(e), true))
      .finally(() => {
        send.disabled = false;
      });
  }
  send.addEventListener("click", submit);
  ask.addEventListener("keydown", (e) => {
    if (e.key === "Enter" && !e.isComposing) {
      e.preventDefault();
      submit();
    }
  });
  clear.addEventListener("click", () => {
    history = [];
    log.replaceChildren();
  });

  function refresh() {
    if (!native) {
      for (const node of [pick, url, model, list, save, key, keySave, keyRemove, ownAdd, assistantSwitch]) node.disabled = true;
      setText(keyState, "Open the FormTray app to choose a provider.");
      setText(agentNote, "Open the FormTray app to see the agents on this computer.");
      return;
    }
    engine<ProviderState>("providers").then(show).catch((e) => setText(keyState, `Providers could not be read: ${failure(e)}`));
    void refreshAgents();
  }

  missingHead.hidden = true;
  return {
    model: [
      field("Provider", pick, "OpenCode, OpenCode Go, Anthropic, OpenAI, xAI, Google, OpenRouter, Ollama, LM Studio, or your own. FormTray reaches a provider only when you list its models or ask the assistant, and checks on its own only whether Ollama answers."),
      field("Address", url),
      field("Model", modelControl),
      field("Key", keyControl),
      keyState,
      own,
      ownRemove,
      field("Assistant", assistantSwitch, "Off by default. When it is on, the Assistant section below can run FormTray's own menu commands for you, such as opening an app or a view."),
    ],
    agents: [agentList, missingHead, missingList, agentNote],
    assistant: [el("p", "pf-hint", "Ask in plain words. The assistant runs FormTray's menu commands and says what it did."), log, askRow],
    onAssistant(cb) {
      assistantShown = cb;
      if (state) cb(state.assistant.enabled);
    },
    refresh,
  };
}
