# Security

`sparkllm` is designed as a local inference runtime, not as a public multi-tenant service.

## Defaults

- Default bind address is `127.0.0.1`.
- `0.0.0.0` is rejected unless `security.allow_remote_bind = true`.
- API key support is optional through `server.api_key`.
- Protected routes require `Authorization: Bearer <key>` when configured.
- `/health` intentionally remains unauthenticated for local process checks.
- Basic in-memory rate limiting is enabled by `security.rate_limit_per_minute`.

## Data Movement

No prompt, completion, telemetry, or hardware data is sent outside the machine by default. Network access is only expected when the operator explicitly runs model download commands or custom backend endpoints.

## Secrets

Do not commit:

- `HF_TOKEN`;
- API keys;
- model license credentials;
- `.env` files.

The project `.gitignore` excludes `.env*` files and large model artifacts.

## Remote Exposure

If binding to a remote interface:

1. Set `server.api_key`.
2. Put the service behind TLS.
3. Restrict firewall access.
4. Prefer a local reverse proxy with request body limits.
5. Monitor `/metrics` for abuse.

## Backend Process Risk

`llamacpp` mode executes the configured `llama_cpp_binary` with model and generation arguments. Treat the backend path as trusted operator configuration. Do not let untrusted users modify config files or model paths.
