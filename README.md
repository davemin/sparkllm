# sparkllm

`sparkllm` is a local OpenAI-compatible runtime designed for NVIDIA DGX Spark / GB10 Grace Blackwell. It is intentionally shaped like a practical local inference tool: CLI, model registry, OpenAI-compatible HTTP API, backend adapters, memory planning, quantization policy metadata, and MoE expert-cache abstractions.

This is not a claim that `deepseek-ai/DeepSeek-V4-Flash` will definitely run well on 128 GB unified memory. DeepSeek-V4-Flash is a 284B total-parameter MoE model with about 13B active parameters per token. The routed expert weights still need to be accessible, so it must not be treated like a dense 13B model.

## Why Rust

Rust was chosen over Go for this base because it gives strong typing for backend boundaries, predictable memory behavior, async networking with `tokio`, a mature CLI stack with `clap`, and clean error handling. The first backend is an adapter to llama.cpp (`llama-cli`) plus a mock backend for testing. Future backends can implement the `InferenceBackend` trait for vLLM, SGLang, TensorRT-LLM, or a custom MoE runtime.

## Quick Start

```bash
cd sparkllm
cargo run -- serve --config configs/sparkllm.example.toml
```

The example config uses the mock backend, so the API starts without a model:

```bash
curl http://127.0.0.1:11435/health
curl http://127.0.0.1:11435/v1/models
curl http://127.0.0.1:11435/v1/chat/completions \
  -H 'Content-Type: application/json' \
  -d '{"model":"deepseek-v4-flash","messages":[{"role":"user","content":"Ciao"}],"stream":false}'
```

To use llama.cpp, set:

```toml
[backend]
kind = "llamacpp"
llama_cpp_binary = "llama-cli"
model_path = "/home/dgx/.sparkllm/models/deepseek-v4-flash/model.gguf"
gpu_layers = -1
mmap = true
```

## Install on DGX Spark

On DGX Spark / DGX OS, native installation is recommended before Docker because CUDA, drivers, and unified memory behavior are usually easier to validate directly on the host.

Install system dependencies and Rust/Cargo first:

```bash
sudo apt update
sudo apt install -y build-essential git curl ca-certificates pkg-config libssl-dev cmake
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

Then run the installer from the project root:

```bash
cd sparkllm
chmod +x scripts/install-dgx-spark.sh
scripts/install-dgx-spark.sh
```

The installer creates the local runtime directories:

```text
~/.sparkllm/models
~/.sparkllm/cache
~/.sparkllm/offload
~/.sparkllm/logs
```

It builds `sparkllm --release` and installs the binary to `~/.local/bin` by default. To install somewhere else:

```bash
SPARKLLM_INSTALL_DIR=/usr/local/bin scripts/install-dgx-spark.sh
```

To also clone and build llama.cpp with CUDA support:

```bash
SPARKLLM_BUILD_LLAMACPP=1 scripts/install-dgx-spark.sh
```

After installation, verify the host and start the local API:

```bash
sparkllm doctor --config configs/sparkllm.example.toml
sparkllm serve --config configs/sparkllm.example.toml
```

If `sparkllm` is not found, add the install directory to your shell path:

```bash
export PATH="$HOME/.local/bin:$PATH"
```

## DGX Spark Optimized Workflow

Use this process on DGX Spark when preparing a large MoE model such as DeepSeek-V4-Flash. The goal is to avoid treating the model as a dense 13B model and to keep memory pressure visible before the backend starts.

1. Verify the host:

```bash
sparkllm doctor --config configs/sparkllm.example.toml
nvidia-smi
```

2. Build llama.cpp natively with CUDA:

```bash
SPARKLLM_BUILD_LLAMACPP=1 scripts/install-dgx-spark.sh
```

If llama.cpp is installed outside `PATH`, set its binary path in `configs/sparkllm.example.toml`:

```toml
[backend]
kind = "llamacpp"
llama_cpp_binary = "/home/dgx/.sparkllm/llama.cpp/build/bin/llama-cli"
llama_server_binary = "/home/dgx/.sparkllm/llama.cpp/build/bin/llama-server"
gpu_layers = -1
mmap = true
```

3. Choose the model artifact. For the initial llama.cpp backend, prefer a GGUF quantized artifact. Do not download the full official repository unless you have a backend that supports its DeepSeek V4 architecture and enough disk space.

Install the Hugging Face CLI:

```bash
curl -LsSf https://hf.co/cli/install.sh | bash -s
source "$HOME/.bashrc"
hf auth login
```

Preview the download first:

```bash
mkdir -p ~/.sparkllm/models/deepseek-v4-flash

hf download deepseek-ai/DeepSeek-V4-Flash \
  --local-dir ~/.sparkllm/models/deepseek-v4-flash \
  --dry-run
```

For llama.cpp, download only a compatible GGUF from a quantized repo:

```bash
hf download OWNER/DEEPSEEK-V4-FLASH-GGUF-REPO \
  --local-dir ~/.sparkllm/models/deepseek-v4-flash \
  --include "*.gguf" \
  --max-workers 8
```

Replace `OWNER/DEEPSEEK-V4-FLASH-GGUF-REPO` with the GGUF repository you choose. Keep only one starting quantization locally until you confirm the model loads.

4. Point `sparkllm` to the downloaded GGUF:

```toml
[backend]
kind = "llamacpp"
llama_cpp_binary = "/home/dgx/.sparkllm/llama.cpp/build/bin/llama-cli"
model_path = "/home/dgx/.sparkllm/models/deepseek-v4-flash/model.gguf"
gpu_layers = -1
mmap = true

[runtime]
default_model = "deepseek-v4-flash"
context_size = 4096
max_tokens = 2048
temperature = 0.6
top_p = 0.95
top_k = 40
```

5. Generate the memory plan before serving:

```bash
sparkllm policy plan deepseek-v4-flash --policy low_memory --ctx 4096
sparkllm policy plan deepseek-v4-flash --policy low_memory --ctx 8192
```

For 128 GB unified memory, start with context `4096`. Move to `8192` only if the planner, `nvidia-smi`, and runtime behavior are acceptable. If the planner reports high swap risk, use a smaller quantization, reduce context, reduce expert cache, or change backend.

6. Start locally first:

```bash
sparkllm serve --config configs/sparkllm.example.toml
```

Keep the API on `127.0.0.1` until local tests pass. If you later bind to `0.0.0.0`, set `server.api_key`, keep a firewall in front of the port, and prefer a TLS reverse proxy.

7. Test the API:

```bash
curl http://127.0.0.1:11435/v1/chat/completions \
  -H 'Content-Type: application/json' \
  -d '{
    "model": "deepseek-v4-flash",
    "messages": [{"role": "user", "content": "Rispondi con una frase breve."}],
    "temperature": 0.4,
    "max_tokens": 128,
    "stream": false
  }'
```

8. Benchmark and monitor:

```bash
sparkllm benchmark deepseek-v4-flash
curl http://127.0.0.1:11435/metrics
nvidia-smi
```

If first-token latency is high or the system starts swapping, stop the server and lower context or quantization size before increasing concurrency.

## CLI

```bash
sparkllm serve
sparkllm run deepseek-v4-flash "Ciao" --temperature 0.6 --max-tokens 512 --ctx 4096
sparkllm models
sparkllm list
sparkllm pull deepseek-v4-flash
sparkllm benchmark deepseek-v4-flash
sparkllm doctor
sparkllm policy list
sparkllm policy plan deepseek-v4-flash --policy low_memory --ctx 8192
```

`pull` is conservative. If `HF_TOKEN` is missing, it creates a local placeholder with instructions and returns `HF_AUTH_REQUIRED`. It does not silently download huge artifacts or send data outside the machine.

## API

Implemented endpoints:

- `GET /health`
- `GET /metrics`
- `GET /v1/models`
- `POST /v1/chat/completions`
- `POST /v1/completions`

Streaming responses use OpenAI-style SSE:

```text
data: {"id":"...","object":"chat.completion.chunk","choices":[{"delta":{"content":"..."}}]}
data: [DONE]
```

## Security Defaults

- Binds to `127.0.0.1` by default.
- `0.0.0.0` is rejected unless `security.allow_remote_bind = true`.
- Optional bearer key: `server.api_key = "local-key"`.
- No telemetry or prompt data is sent externally.
- Hugging Face access only happens through explicit pull/download workflows.

See [docs/SECURITY.md](docs/SECURITY.md) for deployment assumptions and remote exposure guidance.

## Laravel

`config/services.php`:

```php
'sparkllm' => [
    'base_url' => env('SPARKLLM_BASE_URL', 'http://127.0.0.1:11435/v1'),
    'api_key' => env('SPARKLLM_API_KEY', 'local'),
    'model' => env('SPARKLLM_MODEL', 'deepseek-v4-flash'),
],
```

Client:

```php
use Illuminate\Support\Facades\Http;

$response = Http::withToken(config('services.sparkllm.api_key'))
    ->post(config('services.sparkllm.base_url').'/chat/completions', [
        'model' => config('services.sparkllm.model'),
        'messages' => [
            ['role' => 'user', 'content' => 'Scrivi una migration Laravel'],
        ],
        'temperature' => 0.4,
        'max_tokens' => 2048,
    ]);
```

## DeepSeek-V4-Flash Caveats

DGX Spark is described as supporting local models up to roughly 200B parameters depending on model format, quantization, backend, context, and memory pressure. DeepSeek-V4-Flash is 284B total parameters. `sparkllm` therefore provides:

- aggressive MoE quantization policy metadata;
- memory planner warnings;
- mmap/offload paths;
- expert cache design;
- lower starting context recommendations;
- explicit backend/model unsupported errors.

See [docs/DEEPSEEK_V4_FLASH.md](docs/DEEPSEEK_V4_FLASH.md).
