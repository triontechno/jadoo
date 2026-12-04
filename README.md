# JADOO

**A native AI assistant for LUX OS.**

JADOO is an assistant-first AI project designed to help people interact with their computer through natural language and voice. Rather than acting only as a chatbot, JADOO aims to understand requests, find information on the device, present useful results, and carry out approved system actions.

> “Find that photo with John's awkward smile.”
>
> JADOO should find the matching image, show a real preview, and provide its filename and exact location.

## Project status

<badge>Early development</badge>

The repository has been created and the architecture is being defined. The capabilities below describe the project direction; they are **goals, not claims that these features are already implemented**. There are no release binaries or installation instructions yet.

## Goals

- **Natural interaction:** understand everyday language, with voice as a first-class interface.
- **Useful computer assistance:** search files and documents, locate images by visual content, and surface relevant information.
- **Real results:** show actual file previews, filenames, and paths rather than fabricated results.
- **Controlled actions:** perform supported system and application actions only with appropriate permissions and user approval.
- **Efficient operation:** target modest hardware while balancing local processing and model capability.
- **Native integration:** work as an OS assistant, not just as a standalone chat window.

## Initial design targets

| Area | Current target |
|---|---|
| Model size | 100M–300M parameters |
| Minimum memory target | 8 GB RAM |
| Primary environment | LUX OS |
| Interaction | Natural language and voice |
| Architecture | Modular assistant with separate language, vision, search, and action components |

These are initial engineering targets, not verified minimum system requirements. Actual requirements will be established through implementation and benchmarking.

## High-level architecture

JADOO is expected to be composed of independently testable components:

1. **Interaction layer** — voice input, speech recognition, text input, and speech output.
2. **Intelligence layer** — language model, intent understanding, reasoning, and conversation context.
3. **Vision layer** — image understanding and visual embeddings for image discovery.
4. **Search layer** — indexing and retrieval across files, documents, metadata, and visual content.
5. **Action layer** — permission-controlled tools for applications and operating-system operations.
6. **Memory layer** — conversation context and user-approved preferences.
7. **OS integration layer** — native services and interfaces exposed through controlled system APIs.

A compact language model is not expected to perform every task by itself. In particular, visual file discovery will require dedicated image-processing and retrieval components in addition to language understanding.

## Engineering principles

- **Safety by design:** no unrestricted privileged command execution. Actions must go through explicit, permission-aware interfaces.
- **Truthful results:** never invent files, paths, previews, system state, or completed actions.
- **Modularity:** keep model inference, indexing, tools, and OS integration separable.
- **Measure before optimizing:** compare implementations against reliable baselines and retain optimizations only when they provide measurable benefits.
- **Binary compatibility, selective ternary computing:** preserve conventional binary interfaces at hardware and OS boundaries. Explore ternary representations internally only where they provide a demonstrated advantage; do not force ternary into every component.

## Example interactions

These are intended use cases:

- “Find the PDF I downloaded yesterday.”
- “Show me photos of Dad at the beach.”
- “Open the document I was editing last night.”
- “Find the screenshot with the blue error message.”
- “How much storage space do I have left?”
- “Move these files into my Projects folder.”

For actions that modify files or system settings, JADOO should request confirmation when appropriate and respect the user's permissions.

## Development

JADOO is under active design. The implementation language, model format, repository layout, training pipeline, and build process will be documented here as they are selected and validated.

There are currently no supported build or run commands. Please do not treat proposed architecture notes as implemented interfaces.

## Contributing

The project is in its initial architecture phase. If you want to contribute, open an issue first to discuss the proposed change and its scope. Contributions should include tests for new behavior and should never weaken permission checks or fabricate system results.

## License

No license has been selected yet. Until a license is added to this repository, all rights are reserved by the copyright holder.
