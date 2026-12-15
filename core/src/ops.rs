use serde_json::{json, Value};

use crate::providers::{self, Provider, Providers};
use crate::{dock, form_secrets, prefs, Engine, Outside, Prefs};

pub const APP_ID: &str = "formtray";

pub const SYSTEM: &str = "You are the assistant inside FormTray, the launcher for the Form family of apps. You act only through the tools you are given: each one runs one of FormTray's own menu commands, exactly as if the person chose it. Run a command only when the person's words ask for what it does, and say in one or two plain sentences what you did or why you did not. You cannot install apps, read files or reach the internet.";

pub fn configure_secrets(android_key: Option<&[u8]>) -> Result<(), String> {
    form_secrets::configure(APP_ID, &prefs::secrets_dir(), android_key, None).map(|_| ()).map_err(|e| format!("keys cannot be kept: {e}"))
}

pub enum Plan {
    Done(Value),
    Models(Provider),
    Send { provider: Provider, anthropic: bool, messages: Vec<Value>, tools: Vec<Value> },
    Agents(Providers),
    Start(String),
}

fn text<'a>(args: &'a Value, key: &str) -> &'a str {
    args.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn flag(args: &Value, key: &str) -> bool {
    args.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn settled(engine: &Engine) -> Providers {
    let mut p = engine.prefs.providers.clone();
    p.settle();
    p
}

pub fn providers_now(engine: &Engine) -> Value {
    let mut rows = providers::rows(&settled(engine));
    rows["assistant"] = json!({ "enabled": engine.prefs.assistant.enabled });
    rows
}

fn provider(engine: &Engine, id: &str) -> Result<Provider, String> {
    settled(engine).get(id).cloned().ok_or_else(|| format!("there is no provider {id:?}"))
}

fn snapshot(engine: &Engine) -> Result<Value, String> {
    serde_json::to_value(engine.snapshot()).map_err(|e| e.to_string())
}

pub fn plan(engine: &mut Engine, cmd: &str, args: &Value) -> Result<Plan, String> {
    let done = |v: Value| Ok(Plan::Done(v));
    match cmd {
        "providers" => done(providers_now(engine)),
        "provider_save" => {
            let given = args.get("provider").cloned().unwrap_or(Value::Null);
            engine.change_settings(|p| p.providers.upsert(&given).map(|_| ()))?;
            done(providers_now(engine))
        }
        "provider_use" => {
            let id = text(args, "id").to_string();
            provider(engine, &id)?;
            engine.change_settings(|p| {
                p.providers.active = id;
                Ok(())
            })?;
            done(providers_now(engine))
        }
        "provider_remove" => {
            let id = text(args, "id").to_string();
            let found = provider(engine, &id)?;
            engine.change_settings(|p| p.providers.remove(&id))?;
            providers::key_remove(&found)?;
            done(providers_now(engine))
        }
        "provider_key" => {
            let found = provider(engine, text(args, "id"))?;
            match args.get("value").and_then(Value::as_str) {
                Some(value) => providers::key_set(&found, value)?,
                None => providers::key_remove(&found)?,
            }
            done(providers_now(engine))
        }
        "provider_models" => Ok(Plan::Models(provider(engine, text(args, "id"))?)),
        "assistant_set" => {
            let on = flag(args, "on");
            engine.change_settings(|p| {
                p.assistant.enabled = on;
                Ok(())
            })?;
            done(providers_now(engine))
        }
        "assistant_send" => {
            if !engine.prefs.assistant.enabled {
                return Err("the assistant is off; turn it on in Settings, Language model".into());
            }
            let active = settled(engine).active().cloned().ok_or("no provider is chosen")?;
            let list = |k: &str| args.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
            Ok(Plan::Send { provider: active, anthropic: flag(args, "anthropic"), messages: list("messages"), tools: list("tools") })
        }
        "agents" => Ok(Plan::Agents(settled(engine))),
        "agent_start" => Ok(Plan::Start(text(args, "id").to_string())),
        "titlebar_get" => done(json!({ "desktop": engine.prefs.desktop_titlebar })),
        "titlebar_set" => {
            let desktop = flag(args, "desktop");
            engine.change_settings(|p| {
                p.desktop_titlebar = desktop;
                Ok(())
            })?;
            done(json!({ "desktop": desktop }))
        }
        "snapshot" => {
            if let Some(given) = args.get("outside").filter(|v| !v.is_null()) {
                let outside: Outside = serde_json::from_value(given.clone()).map_err(|e| format!("the Android app list is not readable: {e}"))?;
                engine.set_outside(outside);
            }
            done(snapshot(engine)?)
        }
        "set_prefs" => {
            let next: Prefs = serde_json::from_value(args.get("prefs").cloned().unwrap_or(Value::Null)).map_err(|e| format!("the settings are not readable: {e}"))?;
            engine.set_prefs(next).map_err(|e| e.to_string())?;
            done(snapshot(engine)?)
        }
        "set_hotkey" => {
            engine.set_hotkey(text(args, "action"), text(args, "chord"))?;
            done(snapshot(engine)?)
        }
        "open_record" => {
            let app = engine.touch(text(args, "id")).map_err(|e| e.to_string())?;
            done(json!({ "id": app.id, "name": app.name, "identifiers": app.identifiers }))
        }
        "packages" => done(Value::Object(engine.registry.apps.iter().map(|a| (a.id.clone(), json!(a.identifiers))).collect())),
        "note_view" => {
            engine.note_view(text(args, "view"));
            done(Value::Null)
        }
        other => Err(format!("FormTray has no engine command {other:?}")),
    }
}

pub fn finish(plan: Plan) -> Result<Value, String> {
    match plan {
        Plan::Done(v) => Ok(v),
        Plan::Models(p) => Ok(json!({ "id": p.id, "models": providers::models(&p)? })),
        Plan::Send { provider, anthropic, messages, tools } => providers::send(&provider, anthropic, SYSTEM, &messages, &tools),
        Plan::Agents(p) => Ok(json!(dock::rows(&p))),
        Plan::Start(id) => dock::start(&id),
    }
}

pub fn call(engine: &mut Engine, cmd: &str, args: &Value) -> Result<Value, String> {
    finish(plan(engine, cmd, args)?)
}
