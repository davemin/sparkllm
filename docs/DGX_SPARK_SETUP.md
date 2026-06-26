# DGX Spark Setup

Run:

```bash
scripts/install-dgx-spark.sh
```

The script checks OS and architecture, creates:

- `~/.sparkllm/models`
- `~/.sparkllm/cache`
- `~/.sparkllm/offload`
- `~/.sparkllm/logs`

It can also build llama.cpp with CUDA when requested.

Native DGX OS is preferred for GPU inference because container CUDA access, driver versions, and unified memory behavior can vary.
