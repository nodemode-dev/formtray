use std::io::Read;
use std::time::Duration;

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{json, Value};

use crate::form_secrets;

pub const PRESETS: [(&str, &str, &str); 9] = [
    ("opencode-zen", "OpenCode", "https://opencode.ai/inference/openai/v1"),
    ("opencode-go", "OpenCode Go", "https://opencode.ai/zen/go/v1"),
    ("anthropic", "Anthropic", "https://api.anthropic.com/v1"),
    ("openai", "OpenAI", "https://api.openai.com/v1"),
    ("xai", "xAI", "https://api.x.ai/v1"),
    ("google", "Google", "https://generativelanguage.googleapis.com/v1beta/openai"),
    ("openrouter", "OpenRouter", "https://openrouter.ai/api/v1"),
    ("ollama", "Ollama", "http://127.0.0.1:11434/v1"),
    ("lmstudio", "LM Studio", "http://127.0.0.1:1234/v1"),
];
const EDITABLE: [&str; 1] = ["ollama"];
const KEYLESS: [&str; 2] = ["ollama", "lmstudio"];
const ANSWER_LIMIT: u64 = 8 * 1024 * 1024;
const LONGEST_KEY: usize = 16 * 1024;
const OPENCODE_INFERENCE: &str = "https://opencode.ai/inference/";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provider {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub base_url: String,
    #[serde(default)]
    pub model: String,
    pub key_ref: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Providers {
    pub active: String,
    #[serde(default)]
    pub list: Vec<Provider>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Assistant {
    #[serde(default)]
    pub enabled: bool,
}

pub fn lenient<'de, D: Deserializer<'de>, T: for<'a> Deserialize<'a> + Default>(d: D) -> Result<T, D::Error> {
    let value = Value::deserialize(d)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

impl Default for Providers {
    fn default() -> Self {
        let mut p = Providers { active: PRESETS[0].0.to_string(), list: Vec::new() };
        p.settle();
        p
    }
}

fn preset(id: &str, name: &str, base_url: &str) -> Provider {
    Provider { id: id.into(), kind: "preset".into(), name: name.into(), base_url: base_url.into(), model: String::new(), key_ref: format!("provider:{id}") }
}

impl Providers {
    pub fn settle(&mut self) {
        for (id, name, url) in PRESETS {
            match self.list.iter_mut().find(|p| p.id == id) {
                Some(found) => {
                    found.kind = "preset".into();
                    found.name = name.into();
                    found.key_ref = format!("provider:{id}");
                    let older_opencode = id == "opencode-zen" && found.base_url.trim_end_matches('/') == "https://opencode.ai/zen/v1";
                    if (!EDITABLE.contains(&id) && !older_opencode) || found.base_url.trim().is_empty() {
                        found.base_url = url.into();
                    }
                }
                None => self.list.push(preset(id, name, url)),
            }
        }
        self.list.retain(|p| p.kind == "preset" || p.kind == "custom");
        for p in self.list.iter_mut().filter(|p| p.kind == "custom") {
            p.key_ref = format!("provider:{}", p.id);
        }
        let order = |p: &Provider| PRESETS.iter().position(|(id, _, _)| *id == p.id).unwrap_or(PRESETS.len());
        self.list.sort_by_key(order);
        if !self.list.iter().any(|p| p.id == self.active) {
            self.active = PRESETS[0].0.to_string();
        }
    }

    pub fn get(&self, id: &str) -> Option<&Provider> {
        self.list.iter().find(|p| p.id == id)
    }

    pub fn active(&self) -> Option<&Provider> {
        self.get(&self.active)
    }

    fn next_custom_id(&self) -> String {
        (1..).map(|n| format!("custom-{n}")).find(|id| self.get(id).is_none()).unwrap_or_else(|| "custom-1".into())
    }

    pub fn upsert(&mut self, given: &Value) -> Result<String, String> {
        let text = |k: &str| given.get(k).and_then(Value::as_str).map(str::trim).unwrap_or_default().to_string();
        let id = text("id");
        let model = text("model");
        let base_url = text("base_url").trim_end_matches('/').to_string();
        if let Some(found) = self.list.iter_mut().find(|p| p.id == id && p.kind == "preset") {
            found.model = model;
            if EDITABLE.contains(&found.id.as_str()) && !base_url.is_empty() {
                url_problem(&base_url, true)?;
                found.base_url = base_url;
            }
            return Ok(id);
        }
        let name = text("name");
        if name.is_empty() || name.chars().count() > 60 {
            return Err("a custom provider has a name of 1 to 60 characters".into());
        }
        url_problem(&base_url, false)?;
        let id = if id.starts_with("custom-") && self.get(&id).is_some() { id } else { self.next_custom_id() };
        let row = Provider { id: id.clone(), kind: "custom".into(), name, base_url, model, key_ref: format!("provider:{id}") };
        match self.list.iter_mut().find(|p| p.id == id) {
            Some(found) => *found = row,
            None => self.list.push(row),
        }
        Ok(id)
    }

    pub fn remove(&mut self, id: &str) -> Result<(), String> {
        let at = self.list.iter().position(|p| p.id == id && p.kind == "custom").ok_or_else(|| format!("{id:?} is not a custom provider"))?;
        self.list.remove(at);
        if self.active == id {
            self.active = PRESETS[0].0.to_string();
        }
        Ok(())
    }
}

fn url_problem(url: &str, local_any: bool) -> Result<(), String> {
    let loopback = ["http://127.0.0.1:", "http://127.0.0.1/", "http://localhost:", "http://localhost/", "http://[::1]:"].iter().any(|p| url.starts_with(p));
    let plain_http = url.starts_with("http://") && url.len() > 7;
    if url.starts_with("https://") && url.len() > 8 || loopback || ((local_any || cfg!(target_os = "android")) && plain_http) {
        return Ok(());
    }
    Err(format!("{url:?} is not an https address, or an http address on this device"))
}

fn secret_error(e: form_secrets::SecretsError) -> String {
    format!("the key store cannot be used: {e}")
}

pub fn key_set(p: &Provider, value: &str) -> Result<(), String> {
    let value = value.trim();
    if value.is_empty() || value.len() > LONGEST_KEY {
        return Err(format!("a key is 1 to {LONGEST_KEY} bytes"));
    }
    form_secrets::set(&p.key_ref, value).map_err(secret_error)
}

pub fn key_remove(p: &Provider) -> Result<(), String> {
    form_secrets::delete(&p.key_ref).map_err(secret_error)
}

pub fn key_of(p: &Provider) -> Result<Option<String>, String> {
    Ok(form_secrets::get(&p.key_ref).map_err(secret_error)?.filter(|k| !k.is_empty()))
}

pub fn needs_key(p: &Provider) -> bool {
    !KEYLESS.contains(&p.id.as_str())
}

pub fn rows(providers: &Providers) -> Value {
    let known = form_secrets::known().map_err(secret_error);
    let list: Vec<Value> = providers
        .list
        .iter()
        .map(|p| {
            let (key, key_end, key_error) = match &known {
                _ if !needs_key(p) => (Value::Null, "", Value::Null),
                Ok(known) => (json!(known.contains_key(&p.key_ref)), known.get(&p.key_ref).map(String::as_str).unwrap_or_default(), Value::Null),
                Err(e) => (json!(false), "", json!(e)),
            };
            json!({ "id": p.id, "kind": p.kind, "name": p.name, "base_url": p.base_url, "model": p.model, "key_ref": p.key_ref, "key": key, "key_end": key_end, "key_error": key_error, "editable_url": p.kind == "custom" || EDITABLE.contains(&p.id.as_str()) })
        })
        .collect();
    let kept = form_secrets::where_().ok();
    json!({ "active": providers.active, "list": list, "keys": kept })
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(10)).timeout(Duration::from_secs(180)).build()
}

fn anthropic_api(p: &Provider) -> bool {
    p.id == "anthropic"
}

fn with_key(mut request: ureq::Request, key: Option<&str>, anthropic: bool) -> ureq::Request {
    if let Some(key) = key {
        request = if anthropic { request.set("x-api-key", key) } else { request.set("Authorization", &format!("Bearer {key}")) };
    }
    if anthropic {
        request = request.set("anthropic-version", "2023-06-01");
    }
    request
}

fn read(response: ureq::Response) -> Result<Value, String> {
    let mut body = String::new();
    response.into_reader().take(ANSWER_LIMIT).read_to_string(&mut body).map_err(|e| e.to_string())?;
    serde_json::from_str(&body).map_err(|_| "the provider's answer is not JSON".to_string())
}

fn failure(p: &Provider, e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(code, response) => {
            let said = read(response).ok().and_then(|v| v.pointer("/error/message").or_else(|| v.get("error")).and_then(Value::as_str).map(str::to_string)).unwrap_or_default();
            let said: String = said.chars().take(300).collect();
            format!("{} answered {code}{}", p.name, if said.is_empty() { String::new() } else { format!(": {said}") })
        }
        ureq::Error::Transport(t) => format!("{} could not be reached at {} ({})", p.name, p.base_url, t.kind()),
    }
}

fn endpoint(p: &Provider, path: &str) -> String {
    if p.id == "opencode-zen" && p.base_url.starts_with(OPENCODE_INFERENCE) {
        match path {
            "models" => return format!("{OPENCODE_INFERENCE}v1/models"),
            "messages" => return format!("{OPENCODE_INFERENCE}anthropic/v1/messages"),
            _ => {}
        }
    }
    format!("{}/{path}", p.base_url)
}

fn usable_key(p: &Provider) -> Result<Option<String>, String> {
    let key = key_of(p)?;
    if needs_key(p) && key.is_none() && p.kind == "preset" {
        return Err(format!("{} needs its key first", p.name));
    }
    Ok(key)
}

pub fn models(p: &Provider) -> Result<Vec<Value>, String> {
    let key = usable_key(p)?;
    let request = with_key(agent().get(&endpoint(p, "models")), key.as_deref(), anthropic_api(p));
    let answer = read(request.call().map_err(|e| failure(p, e))?)?;
    let list = answer.get("data").or_else(|| answer.get("models")).and_then(Value::as_array).cloned().unwrap_or_default();
    Ok(list
        .iter()
        .filter_map(|m| {
            let id = m.get("id").and_then(Value::as_str)?.to_string();
            let messages = says_anthropic(m);
            Some(json!({ "id": id, "name": m.get("display_name").or_else(|| m.get("name")).and_then(Value::as_str).unwrap_or(&id), "anthropic": messages }))
        })
        .collect())
}

pub fn answers(base_url: &str) -> bool {
    if base_url.is_empty() {
        return false;
    }
    let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(2)).build();
    agent.get(&format!("{}/models", base_url.trim_end_matches('/'))).call().is_ok()
}

fn says_anthropic(entry: &Value) -> bool {
    match entry {
        Value::Object(map) => map.iter().any(|(k, v)| k != "id" && says_anthropic(v)),
        Value::Array(list) => list.iter().any(says_anthropic),
        Value::String(s) => s.to_lowercase().contains("anthropic"),
        _ => false,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wire {
    Chat,
    Messages,
    Responses,
}

pub fn wire_for(p: &Provider, model: &str, anthropic_model: bool) -> Wire {
    if anthropic_api(p) {
        return Wire::Messages;
    }
    if p.id == "opencode-zen" {
        if model.starts_with("gpt-") {
            return Wire::Responses;
        }
        if anthropic_model {
            return Wire::Messages;
        }
    }
    Wire::Chat
}

fn chat_body(model: &str, system: &str, messages: &[Value], tools: &[Value]) -> Value {
    let mut all = vec![json!({ "role": "system", "content": system })];
    all.extend(messages.iter().cloned());
    let tools: Vec<Value> = tools.iter().map(|t| json!({ "type": "function", "function": { "name": t["name"], "description": t["description"], "parameters": t["parameters"] } })).collect();
    let mut body = json!({ "model": model, "messages": all });
    if !tools.is_empty() {
        body["tools"] = json!(tools);
    }
    body
}

fn messages_body(model: &str, system: &str, messages: &[Value], tools: &[Value]) -> Value {
    let mut out: Vec<Value> = Vec::new();
    for m in messages {
        let role = m["role"].as_str().unwrap_or("user");
        let block = match role {
            "tool" => json!({ "role": "user", "content": [{ "type": "tool_result", "tool_use_id": m["tool_call_id"], "content": m["content"].as_str().unwrap_or_default() }] }),
            "assistant" => {
                let mut content = Vec::new();
                if let Some(text) = m["content"].as_str().filter(|t| !t.is_empty()) {
                    content.push(json!({ "type": "text", "text": text }));
                }
                for call in m["tool_calls"].as_array().into_iter().flatten() {
                    let input: Value = serde_json::from_str(call["function"]["arguments"].as_str().unwrap_or("{}")).unwrap_or(json!({}));
                    content.push(json!({ "type": "tool_use", "id": call["id"], "name": call["function"]["name"], "input": input }));
                }
                json!({ "role": "assistant", "content": content })
            }
            _ => json!({ "role": "user", "content": m["content"].as_str().unwrap_or_default() }),
        };
        let same = out.last().is_some_and(|l: &Value| l["role"] == block["role"] && l["content"].is_array() && block["content"].is_array());
        if same {
            let extra = block["content"].as_array().cloned().unwrap_or_default();
            if let Some(list) = out.last_mut().and_then(|l| l["content"].as_array_mut()) {
                list.extend(extra);
            }
        } else {
            out.push(block);
        }
    }
    let tools: Vec<Value> = tools.iter().map(|t| json!({ "name": t["name"], "description": t["description"], "input_schema": t["parameters"] })).collect();
    let mut body = json!({ "model": model, "max_tokens": 2048, "system": system, "messages": out });
    if !tools.is_empty() {
        body["tools"] = json!(tools);
    }
    body
}

fn responses_body(model: &str, system: &str, messages: &[Value], tools: &[Value]) -> Value {
    let mut input = Vec::new();
    for m in messages {
        match m["role"].as_str().unwrap_or("user") {
            "tool" => input.push(json!({ "type": "function_call_output", "call_id": m["tool_call_id"], "output": m["content"].as_str().unwrap_or_default() })),
            "assistant" => {
                if let Some(text) = m["content"].as_str().filter(|t| !t.is_empty()) {
                    input.push(json!({ "role": "assistant", "content": text }));
                }
                for call in m["tool_calls"].as_array().into_iter().flatten() {
                    input.push(json!({ "type": "function_call", "call_id": call["id"], "name": call["function"]["name"], "arguments": call["function"]["arguments"] }));
                }
            }
            _ => input.push(json!({ "role": "user", "content": m["content"].as_str().unwrap_or_default() })),
        }
    }
    let tools: Vec<Value> = tools.iter().map(|t| json!({ "type": "function", "name": t["name"], "description": t["description"], "parameters": t["parameters"] })).collect();
    let mut body = json!({ "model": model, "instructions": system, "input": input });
    if !tools.is_empty() {
        body["tools"] = json!(tools);
    }
    body
}

fn call(id: &str, name: &str, arguments: String) -> Value {
    json!({ "id": id, "type": "function", "function": { "name": name, "arguments": arguments } })
}

fn reply_of(wire: Wire, answer: &Value) -> Value {
    let (text, calls): (String, Vec<Value>) = match wire {
        Wire::Chat => {
            let m = &answer["choices"][0]["message"];
            let calls = m["tool_calls"].as_array().cloned().unwrap_or_default();
            (m["content"].as_str().unwrap_or_default().to_string(), calls.iter().map(|c| call(c["id"].as_str().unwrap_or_default(), c["function"]["name"].as_str().unwrap_or_default(), c["function"]["arguments"].as_str().unwrap_or("{}").to_string())).collect())
        }
        Wire::Messages => {
            let blocks = answer["content"].as_array().cloned().unwrap_or_default();
            let text = blocks.iter().filter(|b| b["type"] == "text").filter_map(|b| b["text"].as_str()).collect::<Vec<_>>().join("\n");
            let calls = blocks.iter().filter(|b| b["type"] == "tool_use").map(|b| call(b["id"].as_str().unwrap_or_default(), b["name"].as_str().unwrap_or_default(), b["input"].to_string())).collect();
            (text, calls)
        }
        Wire::Responses => {
            let items = answer["output"].as_array().cloned().unwrap_or_default();
            let text = items.iter().filter(|i| i["type"] == "message").flat_map(|i| i["content"].as_array().cloned().unwrap_or_default()).filter(|c| c["type"] == "output_text").filter_map(|c| c["text"].as_str().map(str::to_string)).collect::<Vec<_>>().join("\n");
            let calls = items.iter().filter(|i| i["type"] == "function_call").map(|i| call(i["call_id"].as_str().unwrap_or_default(), i["name"].as_str().unwrap_or_default(), i["arguments"].as_str().unwrap_or("{}").to_string())).collect();
            (text, calls)
        }
    };
    json!({ "role": "assistant", "content": text, "tool_calls": calls })
}

pub fn send(p: &Provider, anthropic_model: bool, system: &str, messages: &[Value], tools: &[Value]) -> Result<Value, String> {
    let model = p.model.trim();
    if model.is_empty() {
        return Err(format!("choose a model for {} first", p.name));
    }
    let key = usable_key(p)?;
    let wire = wire_for(p, model, anthropic_model);
    let (path, body) = match wire {
        Wire::Chat => ("chat/completions", chat_body(model, system, messages, tools)),
        Wire::Messages => ("messages", messages_body(model, system, messages, tools)),
        Wire::Responses => ("responses", responses_body(model, system, messages, tools)),
    };
    let anthropic = wire == Wire::Messages;
    let mut request = with_key(agent().post(&endpoint(p, path)), key.as_deref(), anthropic);
    if anthropic && !anthropic_api(p) {
        if let Some(key) = key.as_deref() {
            request = request.set("Authorization", &format!("Bearer {key}"));
        }
    }
    let answer = read(request.set("Content-Type", "application/json").send_string(&body.to_string()).map_err(|e| failure(p, e))?)?;
    Ok(reply_of(wire, &answer))
}
