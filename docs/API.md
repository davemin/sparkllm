# API

Base URL:

```text
http://127.0.0.1:11435/v1
```

If `server.api_key` is configured:

```http
Authorization: Bearer local-key
```

## Chat

```bash
curl http://127.0.0.1:11435/v1/chat/completions \
  -H 'Content-Type: application/json' \
  -H 'Authorization: Bearer local-key' \
  -d '{
    "model": "deepseek-v4-flash",
    "messages": [{"role": "user", "content": "Ciao"}],
    "temperature": 0.6,
    "max_tokens": 1024,
    "stream": false
  }'
```

## Completions

```bash
curl http://127.0.0.1:11435/v1/completions \
  -H 'Content-Type: application/json' \
  -d '{"model":"deepseek-v4-flash","prompt":"Ciao","max_tokens":128}'
```

## Models

```bash
curl http://127.0.0.1:11435/v1/models
```
