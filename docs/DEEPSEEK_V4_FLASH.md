# DeepSeek-V4-Flash

The bundled manifest describes:

- 284B total parameters.
- About 13B active parameters per token.
- 256 routed experts.
- 6 routed experts per token.
- 1 shared expert.
- 43 layers.
- hidden size 4096.
- MoE intermediate size 2048.

The active parameter count is not enough for memory planning. Routed expert weights must still be accessible through memory, mmap, SSD offload, or a backend-specific expert paging strategy.

On a 128 GB unified memory DGX Spark target, start with:

- context 4096 or 8192;
- `low_memory` or `experimental_ultra_low` policy;
- mmap enabled;
- expert cache capped;
- compatible GGUF if available;
- explicit fallback when the backend does not support DeepSeek V4 components.

Run:

```bash
sparkllm policy plan deepseek-v4-flash --policy low_memory --ctx 8192
```

If the estimated plan exceeds target memory, reduce context, use a smaller quantization, reduce expert cache, or choose a backend with better MoE paging.
