# koharu-llm

Koharu's language models.

A language model runs on this machine, in-process on llama.cpp, so nothing
listens on a port and one GPU's memory is planned in one place, or at a hosted
provider the user chose. Every model is a rig model [rig], so translation and
the agent work the same whichever one answers. Where it follows an established
product, it cites it; the links are under [Sources](#sources).

## Goal

The user picks a model by name, local or hosted, and nothing else in Koharu
changes. A local model is one more provider, with the same requests, streams,
tools, and structured answers as a hosted one, and a page's text goes to a
provider only when the user picked that provider.

## 1. Naming and connecting

| Part | Model | Cite |
|---|---|---|
| name | `vendor/model`, as rig names a model, such as `anthropic/claude-opus-5-5` or `koharu/index-translate-9b` | |
| quantization | one of Koharu's own models takes it after a colon, `koharu/index-translate-9b:Q8_0`, and otherwise loads its first | Ollama names a model `model:tag` [Ollama API] |
| a server's address | `[providers]` holds a vendor's `base_url` by its rig name, such as a remote Ollama; the interface offers it for the servers the user names: Ollama, LM Studio, and an OpenAI-compatible one | Codex's `[model_providers]` [Codex config] |
| OpenAI-compatible | one server at the base URL the user gives, such as a relay, spoken to in Chat Completions, which such servers speak far more widely than Responses; its `/models` list says nothing else of what a model can do but, from some servers, the context window, which `[providers]` overrides | Zed's OpenAI-compatible provider [Zed providers]; DeepSeek Harness reads the window from `/models` [dsh discovery] |
| credentials | API keys and sign-ins live in Koharu's encrypted secrets, under the vendor's name; no environment variable is read | |
| sign-in | `chatgpt`, `copilot` and `grok` sign in with the user's plan in place of a key: ChatGPT through rig's sign-in, the route Codex takes; GitHub Copilot with GitHub's device code through rig's sign-in, exchanged for a Copilot session at its plan's API root, a sign-in Copilot refuses deleted; and Grok, a SuperGrok or X Premium plan, with xAI's device code through xAI's shared client, its requests going to the endpoint the Grok CLI uses | OpenCode signs in to Copilot with GitHub's device code [OpenCode Copilot]; Hermes Agent and OpenClaw sign in to xAI so [Hermes xAI] [OpenClaw xAI] |
| Antigravity | a Google AI plan is reached through the Antigravity CLI, over the Agent Client Protocol: the user's own, or one Koharu downloads as they sign in. It signs in and keeps the sign-in. It runs in a temporary folder, so the user's settings stay out of it and the pages out of their history. Each request is a session of its default agent, with Koharu's instructions added to its own; what it asks permission for is refused, and a reply that reaches for a tool fails, as a page's text isn't to be trusted with one. A conversation keeps inside 160,000 bytes, as the program cuts a longer prompt off without saying so | its ACP server [Antigravity ACP]; rig's bridge runs it, with tools of its own [rig bridge] |
| drawing | an image model draws an image again as a prompt asks: GPT Image 2 with an OpenAI key or a ChatGPT plan, at the edits endpoint Codex's image tool uses; Nano Banana 3 with a Gemini key, through rig; and Antigravity's `generate_image`, whose program runs an agent with that tool alone, on an image in its folder, and any other tool it reaches for ends the reply | Codex's image client [Codex images] |
| listing | every model the user can pick, from each vendor with a key, and its image model beside them; one that needs a key and has none lists nothing, and a list that fails is left out | LM Studio's own list says what its models can do [LM Studio list] |
| what a model can do | rig's catalog says; a model it knows as neither calling tools nor keeping to a schema, such as an embedding model, is dropped, and one it doesn't know is offered with its limits unknown | |
| retries | a request is sent again when its reply says it failed for now, as a 429 or 5xx does, or its connection was lost before one: up to 9 times, or 3 for a model list, which the interface waits for, after the wait the reply names, else until its rate-limit headers say a spent allowance resets, else one growing from 1 second to 30. A spent quota, a wait over 2 minutes, and a server that can't be reached fail at once | Gemini CLI tries 10 times, up to 30 seconds apart [Gemini CLI retries]; OpenAI's Python library doesn't retry past 2 minutes [OpenAI retries] |
| waiting | a reply is waited for until it ends or the user stops it, however long its server says nothing, as while it loads a model, reads a long prompt, or thinks | |
| storing | a vendor is asked not to store replies in the Responses format, which OpenAI and xAI otherwise do for 30 days; the Grok plan's own endpoint isn't asked | [OpenAI data controls], [xAI Responses] |

## 2. Structured answers

A translation answers in a shape a schema describes, kept to it the way each
vendor keeps to one:

| Vendor | Credential | Keeps to a schema by |
|---|---|---|
| `koharu` | none | a grammar compiled from the schema, which sampling can't leave, so even a small model writes an answer translation can read |
| `openai`, `anthropic`, `gcp.gemini`, `xai` | API key | the provider's own structured outputs [OpenAI structured outputs] |
| `grok` | sign-in | xAI's own, as `xai` |
| `mistral`, `zai`, `xiaomimimo`, `cohere`, `opencode`, `opencode-go`, `groq`, `venice`, `doubleword` | API key | the provider's own, which rig sends the schema to |
| `openrouter` | API key | the provider's own, routed only to hosts that keep to it |
| `chatgpt`, `copilot`, `antigravity` | sign-in | asking in the prompt; Copilot relays to several vendors, which may not all take a schema, and Antigravity's program has no setting for one |
| `deepseek`, `minimax`, `moonshot`, `together`, `huggingface` | API key | asking in the prompt; rig drops the schema for all but MiniMax |
| `openai-compatible` | optional key | asking in the prompt, as the server may take no schema |
| `ollama`, `lmstudio` | optional key | the server's own |

rig checks an answer against its schema whichever way it was kept. One that
doesn't fit is asked for once more and then fails; one the token limit cut off
fails at once, as the cut answer would leave the next less room, and so does one
its provider filtered.

## 3. Local models

| Part | Model | Cite |
|---|---|---|
| catalog | each model pinned to a Hugging Face commit, with its quantizations, its vision projector if it reads images, how its template writes reasoning and tool calls, its sampling defaults, and the languages it translates into | |
| translation models | only translate, and say so: they take no tools, whatever their template writes | |
| OCR models | only read the text in an image, for koharu-pipeline's recognition, so they aren't among the models a user translates or chats with | |
| loading | llama.cpp's fit measures free memory and shrinks the context, down to 4,096 tokens a sequence, then moves layers to system memory, leaving 1 GiB and the projector free; a projector loads only when images are asked for | llama.cpp's own fit [llama.cpp fit] |
| prompts | the model's own chat template from its GGUF, rendered as llama.cpp renders it with its Jinja engine; a template that reads a message only as typed parts, which would leave out a plain text with no error, gets it as one; a model whose GGUF keeps its base model's template, which can't write the prompt it was trained on, gets one written from its card | |
| decoding | one thread owns the model, and its sequences decode together | llama.cpp's parallel decoding [llama.cpp parallel] |
| drafting | a model whose file holds multi-token-prediction layers drafts with them, three tokens at a time, when it decodes one sequence; its own picks verify the draft in one batch, keeping the drafted tokens they agree with, so the reply is the one decoding a token at a time picks, give or take how batched logits round | llama-server's MTP drafting [llama.cpp MTP] |
| repetition | a reply that ends in one pattern over and over, for 128 tokens and four times, is cut off as at its token limit | vLLM's repetition detection, whose sizes the caller sets [vLLM repetition] |
| sliding windows | a layer that attends to a sliding window keeps that window, not the whole context | llama.cpp's own tools, where its library keeps the whole context by default [llama.cpp SWA] |
| reuse | a request reuses the longest prefix any sequence holds, at least 64 tokens; a recurrent model keeps a checkpoint of its state short of each prompt's end to go back to, with the same answer as decoding the whole prompt again, and one with a sliding window keeps the window there, for a prompt the window has moved past | llama-server's context checkpoints [llama.cpp checkpoints] |
| reasoning and tool calls | read from the reply as it streams, by markers its template writes; a reply held to a schema may reason first, where its prompt left reasoning open or by opening it at its start, and the grammar holds the rest, so markers in the answer are text; a call the token limit cut off never runs | llama.cpp's Gemma 4 grammar: an optional thought, then the schema [llama.cpp Gemma 4] |
| addressed replies | a template can have the model write its reply as messages, each headed by whom it's to: itself to reason, the user, or a tool; the model heads them, but for a reply held to a schema or one with no reasoning and no tools, whose prompt already says whom it's to | llama.cpp's Muse Glimmer and Inkling parsers [llama.cpp Muse Glimmer] [llama.cpp Inkling] |
| reasoning effort | each template names its own levels, so a request's effort goes in under the template's name for it, and no reasoning as the level that says so, where there is one | |

## 4. Context

A conversation keeps inside its model's window with rig's compaction, the pi
coding agent's [pi compaction]:

- **Fitting** summarizes older messages before a request that wouldn't leave the
  model's reserve free; a summary that fails leaves the conversation as it was.
  **Compacting** summarizes now, because the model refused a request as too
  long.
- **A translation model** can't summarize, so its oldest turns are dropped,
  each reply with its turn.
- **Counting** starts from the tokens a provider last reported, because rig's
  estimate of four characters a token undercounts Japanese and Chinese. What a
  compaction keeps is scaled by them too, or it would keep all of a Japanese
  conversation.
- **Summaries** are written by rig's prompts, and the room they keep is capped
  at a quarter of the model's window, which rig's defaults, made for large
  windows, would overrun. Translation, whose history is its project's pages,
  takes the same cap.

## Sources

Read in November 2026.

- [rig], [Ollama API], [Codex config], [OpenAI structured outputs], [LM Studio list], [Zed providers]
- Hosted requests: [Gemini CLI retries], [OpenAI retries], [OpenAI data controls], [xAI Responses]
- xAI's sign-in: [Hermes xAI], [OpenClaw xAI]
- Drawing, in December 2026: [Codex images]
- Antigravity, in December 2026: [Antigravity ACP], [rig bridge]
- Context: [pi compaction]
- llama.cpp: [llama.cpp fit], [llama.cpp parallel], [llama.cpp MTP], [llama.cpp SWA], [llama.cpp checkpoints], [llama.cpp Gemma 4]; in December 2026: [llama.cpp Muse Glimmer], [llama.cpp Inkling]
- Repetition: [vLLM repetition]

[rig]: https://github.com/0xPlaygrounds/rig
[Ollama API]: https://github.com/ollama/ollama/blob/main/docs/api.md
[Codex config]: https://developers.openai.com/codex/config-reference
[Codex images]: https://github.com/openai/codex/blob/ad29dc197acc3e38c27f01969b6826214825e188/codex-rs/codex-api/src/endpoint/images.rs
[OpenAI structured outputs]: https://developers.openai.com/api/docs/guides/structured-outputs
[LM Studio list]: https://lmstudio.ai/docs/developer/rest/list
[Zed providers]: https://zed.dev/docs/ai/llm-providers#openai-api-compatible
[dsh discovery]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/llm/llm-pi-ai/src/discovery.ts#L218-L224
[Gemini CLI retries]: https://github.com/google-gemini/gemini-cli/blob/60f8082b14ffa7f10b608270232f3f57b5abbec8/packages/core/src/utils/retry.ts#L42-L46
[OpenAI retries]: https://github.com/openai/openai-python/blob/804a9af5a5199f36d28dfdf84c7981f0253a3a3f/src/openai/_base_client.py#L922-L930
[OpenAI data controls]: https://platform.openai.com/docs/guides/your-data
[xAI Responses]: https://docs.x.ai/developers/rest-api-reference/inference/responses
[OpenCode Copilot]: https://github.com/anomalyco/opencode/blob/86b6a9d49bca852d3d3395458c27b6e70b2ece5d/packages/core/src/plugin/provider/github-copilot.ts#L456
[Hermes xAI]: https://github.com/NousResearch/hermes-agent/blob/main/hermes_cli/auth_xai.py
[OpenClaw xAI]: https://github.com/openclaw/openclaw/blob/main/extensions/xai/xai-oauth.ts
[Antigravity ACP]: https://antigravity.google/docs/ide/extensions/acp
[rig bridge]: https://github.com/0xPlaygrounds/rig/blob/4b4e4ead1c/plugins/rig-bridge/src/antigravity.rs
[pi compaction]: https://github.com/badlogic/pi-mono/blob/main/packages/coding-agent/docs/compaction.md
[llama.cpp fit]: https://github.com/ggml-org/llama.cpp/blob/785322d17f2d/common/fit.h
[llama.cpp parallel]: https://github.com/ggml-org/llama.cpp/blob/7aca0d2ea8d92b56911233b822db01f9fbb1ae50/examples/parallel/parallel.cpp#L264-L476
[llama.cpp MTP]: https://github.com/ggml-org/llama.cpp/blob/b12914/common/speculative.cpp#L3233-L3301
[llama.cpp SWA]: https://github.com/ggml-org/llama.cpp/pull/13194
[llama.cpp checkpoints]: https://github.com/ggml-org/llama.cpp/pull/15293
[vLLM repetition]: https://github.com/vllm-project/vllm/blob/85a084c38c2c714c6fbdf0bdcd195b7f0301dece/vllm/v1/core/sched/utils.py#L28-L62
[llama.cpp Gemma 4]: https://github.com/ggml-org/llama.cpp/blob/d7d1b632da766f1247456b4f42406a96a0609d93/common/parsers/gemma4.cpp#L344-L351
[llama.cpp Muse Glimmer]: https://github.com/ggml-org/llama.cpp/blob/b13494/common/parsers/muse-glimmer.cpp
[llama.cpp Inkling]: https://github.com/ggml-org/llama.cpp/blob/b13494/common/parsers/inkling.cpp
