# Twerk It Meal for Horizon

Classic Skyblock twerk-to-grow mod (`MIT`, pure sandboxed WebAssembly `mod.wasm`) for Horizon (Minecraft `26.4.1`).

Repeatedly crouching (`Shift`) near saplings, crops, sugar cane, or cactus applies bone meal growth and spawns green particles (`level_event 2011`).

## Server Config (`config/twerking-server.toml`)
- `radius` (`1..=8`, default `3`): horizontal scan radius around the player.
- `chance` (`0.0..=1.0`, default `0.40`): per-plant growth chance per crouch.
- `grow_sugar_cane_and_cactus` (default `true`): also accelerate sugar cane and cactus.
- `max_cane_cactus_height` (`1..=16`, default `3`): maximum growth height for sugar cane and cactus.
