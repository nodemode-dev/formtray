use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::Serialize;
use serde_json::{json, Value};

use crate::providers::Providers;

pub struct Entry {
    pub id: &'static str,
    pub label: &'static str,
    pub programs: &'static [&'static str],
    pub terminal: bool,
    pub hint: &'static str,
}

pub const ENTRIES: [Entry; 8] = [
    Entry { id: "claude-code", label: "Claude Code", programs: &["claude"], terminal: true, hint: "curl -fsSL https://claude.ai/install.sh | bash" },
    Entry { id: "codex", label: "Codex", programs: &["codex"], terminal: true, hint: "npm install -g @openai/codex" },
    Entry { id: "opencode", label: "OpenCode", programs: &["opencode"], terminal: true, hint: "curl -fsSL https://opencode.ai/install | bash" },
    Entry { id: "grok-build", label: "Grok Build", programs: &["grok"], terminal: true, hint: "curl -fsSL https://x.ai/cli/install.sh | bash" },
    Entry { id: "cursor", label: "Cursor", programs: &["cursor-agent", "cursor"], terminal: true, hint: "curl https://cursor.com/install -fsS | bash" },
    Entry { id: "antigravity", label: "Antigravity", programs: &["antigravity"], terminal: false, hint: "https://antigravity.google/download" },
    Entry { id: "ollama", label: "Ollama", programs: &["ollama"], terminal: false, hint: "https://ollama.com/download" },
    Entry { id: "providers", label: "Language model providers", programs: &[], terminal: false, hint: "" },
];

#[derive(Debug, Clone, Serialize)]
pub struct Row {
    pub id: &'static str,
    pub label: &'static str,
    pub found: bool,
    pub program: Option<PathBuf>,
    pub hint: &'static str,
    pub how: &'static str,
}

fn home() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from("."))
}

fn search_path() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    let h = home();
    for extra in [".local/bin", ".claude/local", ".opencode/bin", ".grok/bin", ".npm-global/bin", ".cargo/bin", "bin"] {
        dirs.push(h.join(extra));
    }
    if cfg!(target_os = "macos") {
        dirs.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    }
    if cfg!(target_os = "windows") {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            dirs.push(PathBuf::from(appdata).join("npm"));
        }
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            dirs.push(PathBuf::from(local).join("Programs").join("Ollama"));
        }
    }
    dirs
}

fn find_in(dirs: &[PathBuf], name: &str) -> Option<PathBuf> {
    let names: Vec<String> = if cfg!(target_os = "windows") { ["exe", "cmd", "bat"].iter().map(|e| format!("{name}.{e}")).collect() } else { vec![name.to_string()] };
    dirs.iter().flat_map(|d| names.iter().map(move |n| d.join(n))).find(|p| p.is_file())
}

pub fn find(name: &str) -> Option<PathBuf> {
    find_in(&search_path(), name)
}

fn locate(entry: &Entry) -> Option<PathBuf> {
    entry.programs.iter().find_map(|p| find(p))
}

pub fn rows(providers: &Providers) -> Vec<Row> {
    let ollama_url = providers.get("ollama").map(|p| p.base_url.clone()).unwrap_or_default();
    ENTRIES
        .iter()
        .filter(|e| !cfg!(target_os = "android") || e.id == "providers" || e.id == "ollama")
        .map(|e| {
            let program = locate(e);
            let (found, how) = match e.id {
                "providers" => (true, "providers"),
                "ollama" => (program.is_some() || crate::providers::answers(&ollama_url), "providers"),
                _ => (program.is_some(), if e.terminal { "terminal" } else { "program" }),
            };
            Row { id: e.id, label: e.label, found, program, hint: e.hint, how }
        })
        .collect()
}

fn quiet(mut command: Command) -> Result<(), String> {
    command.current_dir(home()).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    let mut child = command.spawn().map_err(|e| e.to_string())?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

fn program(exe: &Path) -> Command {
    let script = exe.extension().is_some_and(|e| e.eq_ignore_ascii_case("cmd") || e.eq_ignore_ascii_case("bat"));
    if cfg!(target_os = "windows") && script {
        let mut c = Command::new("cmd.exe");
        c.arg("/C").arg(exe);
        c
    } else {
        Command::new(exe)
    }
}

#[cfg(target_os = "macos")]
fn in_terminal(exe: Option<&Path>) -> Result<(), String> {
    let single_quoted = |text: &str| format!("'{}'", text.replace('\'', "'\\''"));
    let line = match exe {
        Some(exe) => format!("cd {} && {}", single_quoted(&home().to_string_lossy()), single_quoted(&exe.to_string_lossy())),
        None => format!("cd {}", single_quoted(&home().to_string_lossy())),
    };
    let script = format!("tell application \"Terminal\" to do script \"{}\"", line.replace('\\', "\\\\").replace('"', "\\\""));
    let mut command = Command::new("osascript");
    command.args(["-e", &script, "-e", "tell application \"Terminal\" to activate"]);
    quiet(command)
}

#[cfg(windows)]
fn in_terminal(exe: Option<&Path>) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
    let mut command = match exe {
        Some(exe) => program(exe),
        None => Command::new("cmd.exe"),
    };
    command.creation_flags(CREATE_NEW_CONSOLE);
    command.current_dir(home());
    command.spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(target_os = "android")]
fn in_terminal(_exe: Option<&Path>) -> Result<(), String> {
    Err("Not available on Android: agents start in Termux from the Android dock".into())
}

#[cfg(not(any(target_os = "macos", windows, target_os = "android")))]
fn in_terminal(exe: Option<&Path>) -> Result<(), String> {
    const TERMINALS: [(&str, &[&str]); 10] = [
        ("x-terminal-emulator", &["-e"]),
        ("gnome-terminal", &["--"]),
        ("konsole", &["-e"]),
        ("xfce4-terminal", &["-x"]),
        ("kitty", &[]),
        ("alacritty", &["-e"]),
        ("foot", &[]),
        ("wezterm", &["start", "--"]),
        ("ptyxis", &["--"]),
        ("xterm", &["-e"]),
    ];
    let chosen = std::env::var("TERMINAL").ok().filter(|t| !t.trim().is_empty());
    let path = search_path();
    let mut tried = Vec::new();
    let candidates: Vec<(String, Vec<&str>)> = chosen.into_iter().map(|t| (t, vec!["-e"])).chain(TERMINALS.iter().map(|(t, a)| (t.to_string(), a.to_vec()))).collect();
    for (terminal, run) in candidates {
        let Some(found) = find_in(&path, &terminal) else {
            tried.push(terminal);
            continue;
        };
        let mut command = Command::new(found);
        if let Some(exe) = exe {
            command.args(&run).arg(exe);
        }
        return quiet(command);
    }
    Err(format!("no terminal program was found (looked for {}); set TERMINAL to yours", tried.join(", ")))
}

pub fn start(id: &str) -> Result<Value, String> {
    if id == "terminal" {
        in_terminal(None)?;
        return Ok(json!({ "id": id, "done": "terminal" }));
    }
    let entry = ENTRIES.iter().find(|e| e.id == id).ok_or_else(|| format!("there is no agent {id:?} in the list"))?;
    if entry.id == "providers" || entry.id == "ollama" {
        return Ok(json!({ "id": id, "done": "providers" }));
    }
    let exe = locate(entry).ok_or_else(|| format!("{} was not found on this computer. To install it: {}", entry.label, entry.hint))?;
    let stem = exe.file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    if entry.terminal && !(entry.id == "cursor" && stem == "cursor") {
        in_terminal(Some(&exe))?;
        return Ok(json!({ "id": id, "done": "terminal", "program": exe }));
    }
    quiet(program(&exe))?;
    Ok(json!({ "id": id, "done": "program", "program": exe }))
}
