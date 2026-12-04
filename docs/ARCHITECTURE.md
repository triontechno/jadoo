# JADOO Architecture

**Status:** Initial implementation architecture  
**Scope:** Core contracts and first tool-runtime milestone

## Product boundary

JADOO is an assistant for LUX OS, not just a conversational interface. It accepts natural-language requests, resolves them into supported capabilities, obtains real information from the host, and presents results. It may perform state-changing actions only through permission-aware adapters.

The language model is one component in this system. It is not the authority for file access, permissions, or claims about host state.

## Component model

| Component | Responsibility | Initial implementation boundary |
|---|---|---|
| Interaction | Text and voice input/output | Input adapters and response rendering |
| Orchestrator | Request lifecycle and component coordination | Rust service |
| Intelligence | Intent understanding and language generation | Replaceable model interface |
| Vision | Image embeddings and visual matching | Separate encoder/index interface |
| Retrieval | File metadata, document, and visual search | Search adapters returning verified records |
| Tool runtime | Executes supported operations | Explicit registry, dispatcher, and authorization |
| Memory | User-approved notes | Opt-in local file store with explicit save/list/forget operations |
| OS integration | LUX services and host APIs | Narrow platform adapters |

## Request lifecycle

1. Receive text, voice transcript, or a supported system event.
2. Normalize it into an `AssistantRequest`.
3. Determine intent and the capabilities needed.
4. Select a registered tool and validate its arguments.
5. Authorize the invocation before execution.
6. Request per-invocation confirmation for mutating operations.
7. Return an `AssistantResponse` containing only verified results.

The repository now includes an interactive Rust CLI. It can dispatch supported filename-search requests through the existing permission-aware runtime and optionally invoke a local GGUF model through a directly spawned `llama.cpp` `llama-cli` process for informational responses. This is inference integration only: it does not train or ship model weights. The first implementation uses a text-oriented tool input contract. The `jadoo-assistant` crate now recognizes a small set of explicit file-search phrases, dispatches only to the registered `files.search` tool, and returns verified artifacts with request correlation. Unsupported requests fail closed with a clarification response. This deterministic parser is not a language model and does not yet understand arbitrary natural language. Persistent memory is now implemented as an opt-in local store in `jadoo-assistant`, with explicit remember/list/forget operations and tests. Voice, semantic vision, and native LUX OS adapters remain future components. The optional local-model path is an early inference adapter and is not yet connected to structured tool selection.

## Tool runtime

The `jadoo-tools` crate provides a registry keyed by stable tool IDs, a `Tool` adapter contract, and an authorization-aware dispatcher. Duplicate IDs and unknown tools are rejected. A tool is not executed when required capabilities are missing, and mutating tools return a confirmation-required outcome until the current invocation is confirmed.

The first adapter is `files.search`. It searches filenames recursively beneath an explicit caller-selected directory and returns actual paths and basic media types. It:
- requires `ReadFiles`;
- rejects empty queries and result limits outside 1–100;
- does not follow symbolic links;
- does not read file contents or image pixels;
- does not search outside the selected root.

This is a real filename search, not semantic image search. Finding a picture based on its visual contents (for example, a person's expression) still requires a dedicated image encoder, an index, and retrieval evaluation.

## Security model

- Tools declare their required capabilities and whether they are read-only or mutating.
- A tool cannot run without every required capability.
- Mutating operations require explicit confirmation for that invocation.
- Confirmation does not grant a missing capability.
- Model output is untrusted input. It must never be executed as a shell command.
- File and system operations must use narrow adapters with validated arguments.
- Filesystem adapters must enforce their declared root boundary and avoid following untrusted links.
- Results must originate from the host or a verifiable tool result; never fabricate paths, previews, or completion claims.

The core crate defines the shared authorization contract. The tools crate applies it before calling adapters. Neither crate grants host permissions by itself; the eventual host integration must supply the permission set.

## Model strategy

Initial target: **100M–300M parameters**, with **8 GB RAM** as the minimum hardware design target. These are targets to validate through profiling, not established guarantees.

The language model must remain replaceable. Visual discovery requires a dedicated image encoder and index; the language model alone is not expected to identify image contents reliably.

Model training, tokenizer selection, quantization policy, and model evaluation remain open decisions until benchmarked. The CLI currently accepts a user-supplied GGUF model and delegates inference to an installed `llama.cpp` executable.

## Binary and ternary computing

JADOO preserves binary compatibility at hardware, device, storage, and operating-system boundaries. Ternary representations may be explored inside model weights or compute kernels only where benchmarks demonstrate a worthwhile advantage over binary baselines.

## Implementation sequence

1. **Core contracts:** request/response types and capability authorization.
2. **Tool runtime:** registry, dispatch, and authorization-aware execution. Implemented in this milestone.
3. **Local search:** first bounded filename-search adapter. Implemented in this milestone; content and visual indexing remain future work.
4. **Assistant orchestration:** implemented a deterministic text intent parser and request runtime for bounded file-name search. This is a narrow baseline, not general natural-language understanding or an LLM.
5. **Model integration:** add a replaceable inference interface and evaluate candidate models.
6. **Vision and voice:** independent visual retrieval and speech adapters. Persistent memory has a tested opt-in local implementation.
7. **LUX integration:** native service boundaries and permission integration.

## Non-goals for this milestone

- No custom kernel.
- No unrestricted shell execution.
- No automatic access to the entire filesystem; the caller supplies a search root.
- No semantic image or document-content search.
- No claim of production-ready voice, model inference, or autonomous actions.
