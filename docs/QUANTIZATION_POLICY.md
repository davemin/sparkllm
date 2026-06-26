# Quantization Policy

Policies are software descriptions. Actual quantization is delegated to the model artifact and backend.

Available policies:

- `quality`: more memory, better sensitive-component preservation.
- `balanced`: compromise profile.
- `low_memory`: intended starting point for 128 GB unified memory.
- `experimental_ultra_low`: attempts lower memory at higher quality risk.

All policies protect:

- router/gate;
- attention;
- embeddings;
- lm_head;
- norms;
- first and last layers relative to middle layers.

The planner estimates weights, KV cache, expert cache, reserve memory, swap risk, and recommendations.
