# Architecture

`sparkllm` is split into stable boundaries:

- `cli`: `clap` commands for serve, run, pull, benchmark, doctor, and policy planning.
- `server`: Axum router, handlers, auth middleware, OpenAI-compatible API.
- `openai`: request and response schemas.
- `backend`: `InferenceBackend` trait plus mock and llama.cpp implementations.
- `models`: TOML model manifests and registry loading.
- `moe`: quantization policy, memory planning, expert cache and routing telemetry placeholders.
- `runtime`: config, paths, hardware doctor, memory snapshots.
- `telemetry`: request counters and NVML placeholder.

The first production backend target is llama.cpp. The adapter currently shells out to `llama-cli` for completions and maps process failures into stable API error codes. A future `llama-server` proxy can share the same trait.

Future backend implementations should only need to implement:

```rust
#[async_trait]
pub trait InferenceBackend {
    fn name(&self) -> &'static str;
    async fn chat(&self, request: ChatCompletionRequest) -> Result<BackendCompletion>;
    async fn complete(&self, request: CompletionRequest) -> Result<BackendCompletion>;
    async fn stream_chat(&self, request: ChatCompletionRequest) -> Result<BoxStream<'static, Result<String>>>;
}
```
