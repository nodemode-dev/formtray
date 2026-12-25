---
name: providers-and-assistant
description: "FormTray's language model providers (OpenCode, OpenCode Go, Anthropic, OpenAI, xAI, Google, OpenRouter, Ollama, LM Studio and the person's own OpenAI-compatible address), where keys are kept, the assistant that runs FormTray's menu commands, and the agent list in Settings, Agents. Use when the person asks how to choose a model, add a key, turn the assistant on, or start Claude Code, Codex, OpenCode, Grok Build, Cursor, Antigravity or Ollama from FormTray."
---

# Providers, the assistant and the agents

## Language model

Settings, Language model (also Go, Language Model in the menus):

- Provider: every preset, plus any the person added. OpenCode uses `https://opencode.ai/inference/openai/v1`; a setting saved with the older `https://opencode.ai/zen/v1` keeps working. OpenCode Go is `https://opencode.ai/zen/go/v1`.
- Address: editable for Ollama, LM Studio and the person's own; on Android Ollama may be at any address.
- Model: typed, or picked after List models.
- Key: Keep key stores it, Remove key forgets it. The line under it says where keys are kept: the system keychain, an encrypted file whose key lives apart from it when there is no keychain, or on Android an encrypted file sealed by the Android Keystore. A key that cannot be read is reported as such, never treated as missing.
- Your own OpenAI-compatible provider: name, address, model and key, then Add and use.

FormTray reaches a provider only when the person lists its models or asks the assistant. The one exception is Ollama: when FormTray starts and when Settings opens, if there is no Ollama program, it checks whether Ollama answers at its address.

## The assistant

Off by default. The Assistant switch under Language model turns it on, and the Assistant section appears. It acts only through FormTray's own menu commands (open an app, a view, a Settings section, a demo), says what it ran, and stops after six steps. It cannot install apps, read files or reach the internet.

## Agents

Settings, Agents lists, on a computer, Claude Code, Codex, OpenCode, Grok Build, Cursor, Antigravity, Ollama and the providers. Installed ones have Start, which opens them in a terminal in the home folder; the rest are under Not found with the line that installs them. FormTray installs nothing. Window, Open Terminal opens a terminal on its own.

On Android the list is the providers, Ollama by its address, and the agents Termux reports (see the android sub-skill). Cursor and Antigravity never appear there.

## What an agent may do

Explain the setting and where it is. An agent cannot change providers or keys for the person; there is no command for it outside Settings.
