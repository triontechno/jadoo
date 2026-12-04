# JADOO model training

## Important distinction

JADOO's Rust application and a trained language model are separate deliverables. The CLI can run a compatible local GGUF model through `llama.cpp`; it does not train a model. A model file must be obtained or trained separately.

## Recommended path

1. **Start with a capable open-weight base model.** Validate the tool-use workflow before attempting pretraining a 100M–300M model from scratch.
2. **Choose a tokenizer and freeze its vocabulary.** The tokenizer must be identical during training and inference.
3. **Build a licensed, deduplicated corpus.** Keep provenance, filtering rules, and train/validation/test splits. Exclude private user files and secrets.
4. **Supervised fine-tuning.** Use curated instruction/response examples and constrained tool-call examples. Tool calls should be structured data, never executable shell text.
5. **Preference and safety tuning.** Reward grounded answers, clarification when uncertain, refusal to invent filesystem results, and confirmation before state-changing actions.
6. **Evaluate.** Measure held-out perplexity, task success, tool argument validity, hallucinations, latency, memory use, and regression tests.
7. **Export and quantize.** Convert to a supported inference format such as GGUF and compare quality/speed across quantization levels.
8. **Integrate behind a replaceable model interface.** The model proposes intents; Rust validates arguments, permissions, and tool results.

## Why not pretrain immediately?

A 100M–300M parameter model trained from random initialization needs a substantial clean token corpus, GPU compute, tokenizer work, repeated evaluation, and deployment optimization. Parameter count alone does not make it useful. A small model trained on too little data will generally be much less capable than a fine-tuned established base model.

## Current repository status

- The CLI's optional `--model` path invokes a locally installed `llama-cli` executable with a GGUF model.
- This is inference integration, not model training.
- No trained JADOO weights are checked into this repository.
- No claim is made that an arbitrary GGUF model can reliably call JADOO tools. Tool selection remains constrained by the Rust runtime.
