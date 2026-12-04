# JADOO

**A native AI assistant for LUX OS.**

JADOO is an assistant-first AI project designed to help people interact with their computer through natural language and voice. It aims to understand requests, find information on the device, present useful results, and carry out approved system actions.

## Current implementation

The repository contains a Rust workspace with:
- Core request/response contracts and capability-based authorization.
- A permission-aware tool registry and bounded local filename search.
- A deterministic assistant orchestrator for file-search requests.
- An interactive CLI with optional local GGUF inference through `llama.cpp`.
- Opt-in persistent local memory with explicit save, list, and forget commands.

The CLI is an early development interface, not a finished desktop assistant. Filename search and opt-in persistent memory are implemented; semantic photo search, speech interaction, and native LUX OS services are not yet implemented. A GGUF model must be supplied separately; this repository does not yet contain trained JADOO weights.

## Build and run

Requires a stable Rust toolchain.

```sh
cargo build --release -p jadoo
```

Search filenames only within a directory you explicitly select:

```sh
cargo run --release -p jadoo -- --root ~/Downloads --allow-read
```

Then type a request such as:

```text
You> Hey Jadoo, find invoice
JADOO> Found 2 matching file(s).
```

The runtime returns actual paths from the selected directory. It does not inspect file contents or image pixels.

Persistent memory is opt-in and stored only at the file path you choose:

```sh
cargo run --release -p jadoo -- --memory ./jadoo-memory.db
```

In the CLI, use `/remember <note>`, `/memories`, and `/forget <id>`. Entries persist across runs; nothing is saved unless you explicitly use `/remember`.

To enable local language-model inference, install a compatible `llama.cpp` build and provide a GGUF model:

```sh
cargo run --release -p jadoo -- --model /path/to/model.gguf
```

If the executable is not named `llama-cli` or is not on `PATH`, pass `--llama-cli /path/to/llama-cli`. Model inference answers general informational questions; it does not grant tools or perform operating-system actions.

## Initial design targets

| Area | Target |
|---|---|
| Model size | 100M–300M parameters |
| Minimum memory target | 8 GB RAM |
| Primary environment | LUX OS |
| Interaction | Natural language and voice |
| Architecture | Modular language, vision, search, action, and memory components |

These are engineering targets, not verified hardware guarantees.

## Architecture and security

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for component boundaries and [docs/MODEL_TRAINING.md](docs/MODEL_TRAINING.md) for the model training strategy.

JADOO does not execute model-generated shell commands. Tools are explicitly registered, permissions are checked before execution, and filesystem search is confined to a caller-selected root. Mutating tools remain disabled until implemented with per-action authorization and confirmation.

## Planned capabilities

- Semantic search across image pixels and document contents.
- Speech-to-text and text-to-speech.
- Native LUX OS integration.
- A JADOO-specific model trained and evaluated for tool use.

These are not represented as implemented until real integrations and tests exist.

## License

No license has been selected yet. Until a license is added, all rights are reserved by the copyright holder.
