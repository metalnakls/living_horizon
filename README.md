# Living Horizon for Minecraft Rust

Private demonstration port of [Living Horizon](https://github.com/MC-Skin-Creator/living-horizon) by clixmods. It draws distant mobs, visual memories of mobs that the client has seen, and positions reported by a compatible server. It does not add those memories to the world's entity list or simulate them.

The native bridge in `src/bridge.rs` observes live mobs on the client tick and gives the renderer visual copies. `src/protocol.rs` decodes version 3–6 server reports, while `src/pages.rs` assembles complete offline-player lists. The client announces the optional positions channel and expires stale player reports. `src/motion.rs` advances the idle pose of visual copies and returns their facing toward the last observed pose near handover. `src/memory.rs` owns their bounded lifetime and forgets a missing mob when its last position becomes observable again. `horizon-mod.toml` pins the engine revision and the three mixin entry points. The engine's existing mob renderer supplies geometry; Distant Horizons supplies far terrain.

Run the focused checks with `rustc --edition 2024 --test src/memory.rs -o /tmp/living-horizon-memory-test && /tmp/living-horizon-memory-test`, and repeat for `src/protocol.rs`, `src/pages.rs` and `src/motion.rs`. Build the native mod with the matching SDK through `horizon-launcher native-build` as described in `docs/modding/src/how-to/native-mods.md` in the engine repository.

This is not yet a full port. A Java server connection remains unverified. Player skins and equipment from reports, persistence, terrain-aware walking, birds, vehicles, settings and model simplification remain to be implemented or verified.
