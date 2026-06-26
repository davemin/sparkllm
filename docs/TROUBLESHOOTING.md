# Troubleshooting

## `BACKEND_NOT_FOUND`

Install llama.cpp or set the correct binary path:

```toml
llama_cpp_binary = "/path/to/llama-cli"
```

## `HF_AUTH_REQUIRED`

Set `HF_TOKEN` or manually place model files under `~/.sparkllm/models/<model-id>`.

## `OUT_OF_MEMORY_RISK`

Use:

```bash
sparkllm policy plan deepseek-v4-flash --policy low_memory --ctx 4096
```

Then reduce context, reduce expert cache, choose a smaller quantization, or use SSD offload.

## `CONTEXT_TOO_LARGE`

`max_tokens` cannot exceed configured context size. Lower `max_tokens` or raise `runtime.context_size` only if memory planning permits it.

## Remote Binding

Binding to `0.0.0.0` requires:

```toml
[security]
allow_remote_bind = true
```

Also configure `server.api_key`, firewall rules, and prefer a local reverse proxy with TLS.
