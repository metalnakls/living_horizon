// Visual copies of last-seen mobs. They never enter the world's entity list.
use crate::game::Game;
use horizon_client::mobs::Mob;
use living_horizon::memory::Memories;
use std::cell::RefCell;
use std::collections::HashSet;

#[derive(Clone)]
struct Picture {
    mob: Mob,
    light: u32,
}

struct State {
    world: (std::path::PathBuf, String),
    tick: u64,
    memories: Memories<[i32; 4], Picture>,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

pub(super) fn clear() {
    STATE.with(|state| *state.borrow_mut() = None);
}

pub(super) fn observe(game: &Game<'_>) {
    let Some(player) = game.player.as_ref().filter(|_| game.title.is_none()) else {
        clear();
        return;
    };
    let dimension = game
        .remote
        .as_ref()
        .map_or_else(|| game.dim.id().to_owned(), |r| r.level.clone());
    let world = (game.save.root.clone(), dimension);
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        if state.as_ref().is_none_or(|s| s.world != world) {
            *state = Some(State {
                world,
                tick: 0,
                memories: Memories::new(2048),
            });
        }
        let state = state.as_mut().unwrap();
        state.tick += 1;
        if state.tick != 1 && state.tick % 20 != 0 {
            return;
        }
        for mob in &game.mobs {
            if (mob.health <= 0.0 || mob.is_invisible() || mob.kind.category == "monster")
                && let Some(id) = game.persist.uuids.get(&mob.id)
            {
                state.memories.forget(id);
            }
        }
        let observations = game.mobs.iter().filter_map(|mob| {
            if mob.health <= 0.0
                || mob.is_invisible()
                || mob.kind.category == "monster"
                || &*mob.kind.id == "minecraft:player"
            {
                return None;
            }
            let id = *game.persist.uuids.get(&mob.id)?;
            let mut copy = mob.clone();
            // A remembered figure no longer receives ticks. Freeze both ends
            // of its interpolation at the last observed position and pose.
            copy.previous = copy.position;
            copy.previous_yaw = copy.yaw;
            copy.previous_body_yaw = copy.body_yaw;
            copy.previous_head_yaw = copy.head_yaw;
            copy.previous_head_pitch = copy.head_pitch;
            Some((
                id,
                Picture {
                    mob: copy,
                    light: game.mob_packed_light(mob, 1.0),
                },
            ))
        });
        state.memories.update(state.tick, observations, |picture| {
            let p = picture.mob.position;
            let dx = p.x - player.position.x;
            let dz = p.z - player.position.z;
            dx * dx + dz * dz < 48.0 * 48.0
                && game.world.is_loaded_at(
                    p.x.floor() as i32,
                    p.y.floor() as i32,
                    p.z.floor() as i32,
                )
        });
    });
}

pub(super) fn draw(
    game: &Game<'_>,
    camera: glam::DVec3,
    alpha: f64,
    out: &mut Vec<horizon_client::mesher::Vertex>,
) {
    let live: HashSet<_> = game
        .mobs
        .iter()
        .filter_map(|mob| game.persist.uuids.get(&mob.id).copied())
        .collect();
    STATE.with(|state| {
        let state = state.borrow();
        let Some(state) = state.as_ref() else { return };
        let atlas = &game.gui.atlas;
        let lookup = |name: &str| atlas.sprites.get(name).map(|r| [r.u0, r.v0, r.u1, r.v1]);
        let mut visible: Vec<_> = state
            .memories
            .distant(&live)
            .filter_map(|picture| {
                let p = picture.mob.position;
                let distance = (glam::DVec3::new(p.x, p.y, p.z) - camera).length_squared();
                (distance <= 512.0 * 512.0).then_some((distance, &picture.mob, picture.light))
            })
            .collect();
        // A server can keep tracking a mob after the vanilla renderer's own
        // entity-distance cutoff. Draw that live mob once beyond the cutoff.
        for mob in &game.mobs {
            if mob.health <= 0.0 || mob.is_invisible() || game.hides_as_camera(mob.id) {
                continue;
            }
            let p = mob.position;
            let distance = (glam::DVec3::new(p.x, p.y, p.z) - camera).length_squared();
            let (w, h, _) = mob.dims();
            let player = &*mob.kind.id == "minecraft:player";
            let edge = (w + h + w) / 3.0 * if player { 10.0 } else { 1.0 };
            let vanilla_range = edge * 64.0 * game.view_scale();
            let limit = if player { 4000.0 } else { 512.0 };
            if distance >= vanilla_range * vanilla_range && distance <= limit * limit {
                visible.push((distance, mob, game.mob_packed_light(mob, alpha)));
            }
        }
        visible.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        for (_, mob, light) in visible.into_iter().take(512) {
            let start = out.len();
            game.mark_entity(start, &mob.kind.id);
            let posed = game.posed_vertices();
            horizon_client::mobs::render::render(
                mob,
                alpha as f32,
                camera,
                &lookup,
                light,
                game.res.mob_data(),
                out,
            );
            game.lit_posed_entity(start..out.len(), posed);
        }
    });
}
