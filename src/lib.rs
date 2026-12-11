//! TACZ-for-Horizon, stage 1: a single hitscan pistol.
//!
//! The item `tacz_horizon:pistol` is declared as data (see `data/`). Right click fires one
//! shot: a ray from the eyes is clipped against blocks and traced against entities, and the
//! first living target in front of the first block takes damage on the server.
use mod_api::{
    ClipBlock, ClipFluid, Hooks, HostSide, InteractionResult, ItemPart, Registrar,
    RegistrationContext, UseItemEvent,
};

/// Maximum shot distance in blocks.
const RANGE: f64 = 64.0;
/// Damage in half hearts (TACZ's pistols deal roughly 5-6 per hit).
const DAMAGE: f32 = 6.0;
/// Entity hitbox growth along the ray, in blocks (forgiving aim).
const MARGIN: f64 = 0.1;

#[derive(Default)]
struct Mod;
struct Pistol;

#[mod_api::horizon_part]
impl ItemPart for Pistol {
    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            // Client: predict the swing; the server decides what the shot hits.
            return Some(InteractionResult::Success);
        };
        let shooter = host.entity(event.player_entity_id as u32)?;
        let level = shooter.level(host)?;
        let from = shooter.eye_position(host)?;
        let dir = shooter.view_vector(host)?;
        let mut to = [0.0; 3];
        for i in 0..3 {
            to[i] = from[i] + dir[i] * RANGE;
        }

        // Stop the ray at the first block, so shots do not go through walls.
        if let Some(hit) = level.clip(host, from, to, ClipBlock::Collider, ClipFluid::None) {
            if !hit.miss {
                to = hit.location;
            }
        }

        // First living entity on the segment takes the hit.
        if let Some(hits) = level.ray_trace_entities(host, from, to, MARGIN, Some(shooter)) {
            for h in hits {
                if host.living(h.entity).is_some() {
                    let _ = h.entity.hurt(host, "minecraft:arrow", DAMAGE, None, Some(shooter));
                    break;
                }
            }
        }
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let key = r.item_key("tacz_horizon:pistol");
        r.item_part(key, Pistol);
    }
}
