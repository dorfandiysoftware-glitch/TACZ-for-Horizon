# TACZ-for-Horizon

A port of the ideas of [TACZ (Timeless and Classics Zero)](https://github.com/MCModderAnchor/TACZ)
to [Horizon](https://gitlab.com/horizon-rust/horizon), Minecraft rewritten in Rust, as a Rust mod.

**Stage 1 (now):** one hitscan pistol. Right click fires: a ray from the eyes is clipped against
blocks and traced against entities; the first living target takes damage on the server.
Not done yet: ammo and magazine, reload, recoil, spread, sounds, animations, gun packs.

## Status — read this
- `src/lib.rs` **type-checks** against the Horizon mod API (`cargo check`), but has **never been run in the game**.
- The item model, texture and the exact item declaration format are still to be done and verified; `data/` and `horizon-mod.toml` are a first guess from the modding book.
- The mod API used here is the NeoForge-style API of the unofficial fork [KubePixel/horizon](https://github.com/KubePixel/horizon); the dependency is pinned to a commit in `Cargo.toml`.

## Licenses
Code: GPL-3.0-or-later (see LICENSE), as TACZ's code is GPL-3.0. TACZ's models, textures and sounds are under CC BY-NC-ND and are **not** copied here; gun assets must come from the player's own packs.
