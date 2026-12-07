# Living Horizon for Minecraft Rust

Private demonstration port of [Living Horizon](https://github.com/MC-Skin-Creator/living-horizon) by clixmods. This first part draws distant mobs and visual memories of mobs that the client has seen. It does not add those memories to the world's entity list or simulate them.

The native bridge in `src/bridge.rs` observes live mobs on the client tick and gives the renderer visual copies. `src/memory.rs` owns their bounded lifetime and forgets a missing mob when its last position becomes observable again. `horizon-mod.toml` pins the engine revision and the three mixin entry points. The engine's existing mob renderer supplies geometry; Distant Horizons supplies far terrain.

Run the focused checks with `rustc --edition 2024 --test src/memory.rs -o /tmp/living-horizon-memory-test && /tmp/living-horizon-memory-test`. Build the native mod with the matching SDK through `horizon-launcher native-build` as described in `docs/modding/src/how-to/native-mods.md` in the engine repository.

This is not yet a full port. Persistence, animation, distant players and server synchronization, birds, vehicles, settings and model simplification remain to be implemented or verified.
