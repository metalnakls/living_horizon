// Visual copies of last-seen mobs. They never enter the world's entity list.
use crate::game::Game;
use horizon_client::mobs::Mob;
use living_horizon::memory::Memories;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

#[derive(Clone)]
struct Picture {
    mob: Mob,
    light: u32,
    plan: Option<living_horizon::paths::Plan>,
    anchor_yaw: f32,
}

struct State {
    world: (std::path::PathBuf, String),
    tick: u64,
    last_player_news: Option<u64>,
    path_retry: HashMap<[i32; 4], u64>,
    memories: Memories<[i32; 4], Picture>,
    shared: HashMap<[i32; 4], Picture>,
    online_players: HashMap<String, Picture>,
    offline_players: HashMap<String, Picture>,
    offline_pages: living_horizon::pages::Pages<living_horizon::protocol::Player>,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

pub(super) fn clear() {
    STATE.with(|state| *state.borrow_mut() = None);
    living_horizon::clear_reports();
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
                last_player_news: None,
                path_retry: HashMap::new(),
                memories: Memories::new(2048),
                shared: HashMap::new(),
                online_players: HashMap::new(),
                offline_players: HashMap::new(),
                offline_pages: Default::default(),
            });
        }
        let state = state.as_mut().unwrap();
        update_shared(game, state);
        state.tick += 1;
        let live: HashSet<_> = game
            .mobs
            .iter()
            .filter_map(|mob| game.persist.uuids.get(&mob.id).copied())
            .collect();
        for (id, picture) in state.memories.distant_mut(&live) {
            idle(picture, *id, state.tick, player.position, game.view_scale());
        }
        for (id, picture) in &mut state.shared {
            if !live.contains(id) {
                idle(picture, *id, state.tick, player.position, game.view_scale());
            }
        }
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
        state.path_retry.retain(|_, until| *until > state.tick);
        let mut budget = 2;
        let observations: Vec<_> = game
            .mobs
            .iter()
            .filter_map(|mob| {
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
                let previous = state
                    .memories
                    .get(&id)
                    .and_then(|picture| picture.plan.as_ref());
                let plan = previous
                    .filter(|plan| {
                        let a = plan.origin();
                        (a[0] - mob.position.x).hypot(a[2] - mob.position.z) < 0.75
                            && (a[1] - mob.position.y).abs() < 0.5
                    })
                    .cloned()
                    .or_else(|| {
                        if budget == 0
                            || state
                                .path_retry
                                .get(&id)
                                .is_some_and(|until| *until > state.tick)
                        {
                            return None;
                        }
                        budget -= 1;
                        let plan = ground_plan(game, mob, id);
                        if plan.is_none() {
                            state.path_retry.insert(id, state.tick + 200);
                        } else {
                            state.path_retry.remove(&id);
                        }
                        plan
                    });
                Some((
                    id,
                    Picture {
                        mob: copy,
                        light: game.mob_packed_light(mob, 1.0),
                        plan,
                        anchor_yaw: mob.body_yaw,
                    },
                ))
            })
            .collect();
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

fn ground_plan(game: &Game<'_>, mob: &Mob, id: [i32; 4]) -> Option<living_horizon::paths::Plan> {
    use horizon_items::blocks::Fluid;
    let p = mob.position;
    let origin = [p.x, p.y, p.z];
    let mut heights = [f64::NAN; 17 * 17];
    let (bx, by, bz) = (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
    for i in 0..17 {
        for j in 0..17 {
            let x = bx + i as i32 - 8;
            let z = bz + j as i32 - 8;
            if !game.world.is_loaded_at(x, by, z) {
                continue;
            }
            let mut open = 2;
            let mut nearest = f64::INFINITY;
            let mut best = f64::NAN;
            for y in (by - 4..=by + 6).rev() {
                let state = game.world.block(x, y, z);
                let facts = game.res.facts().get(state);
                let wet = facts.fluid != Fluid::None;
                let shape = game.block_collision_shape([x, y, z]);
                let bounds = shape.bounds();
                if bounds.is_none() && !wet {
                    open += 1;
                    continue;
                }
                if open >= 2 {
                    let top = y as f64 + bounds.map_or(1.0, |b| b.max_position().y);
                    let gap = (top - p.y).abs();
                    if gap < nearest {
                        nearest = gap;
                        best = if wet || facts.classes.iter().any(|c| c.ends_with("LeavesBlock")) {
                            f64::NAN
                        } else {
                            top
                        };
                    }
                }
                open = 0;
            }
            heights[i * 17 + j] = best;
        }
    }
    let own = 8 * 17 + 8;
    if !heights[own].is_finite() || (heights[own] - p.y).abs() > 0.6 {
        heights[own] = p.y;
    }
    let seed = ((id[0] as u32 as u64) << 32) | id[3] as u32 as u64;
    living_horizon::paths::Plan::choose(
        living_horizon::paths::Ground { origin, heights },
        mob.dims().0,
        seed,
    )
}

// Copies have no simulation tick. Advance only their visual pose; no world entity is moved.
fn idle(
    picture: &mut Picture,
    id: [i32; 4],
    tick: u64,
    viewer: horizon_core::geometry::Vec3,
    scale: f64,
) {
    let seed = ((id[0] as u32 as u64) << 32) | id[3] as u32 as u64;
    let mob = &mut picture.mob;
    mob.previous_head_yaw = mob.head_yaw;
    mob.previous_head_pitch = mob.head_pitch;
    mob.previous_limb_speed = mob.limb_speed;
    mob.limb_speed *= 0.6;
    mob.age = mob.age.wrapping_add(1);
    let p = mob.position;
    let distance =
        ((p.x - viewer.x).powi(2) + (p.y - viewer.y).powi(2) + (p.z - viewer.z).powi(2)).sqrt();
    let (w, h, _) = mob.dims();
    let handover = (w + h + w) / 3.0 * 64.0 * scale;
    let away = 1.0 - living_horizon::motion::home(distance, handover);
    mob.previous = mob.position;
    mob.previous_yaw = mob.yaw;
    mob.previous_body_yaw = mob.body_yaw;
    if let Some(plan) = &picture.plan {
        let pose = plan.sample(tick.wrapping_add(seed % 4000));
        let anchor = plan.origin();
        let target_x = anchor[0] + (pose.position[0] - anchor[0]) * f64::from(away);
        let target_z = anchor[2] + (pose.position[2] - anchor[2]) * f64::from(away);
        let dx = target_x - p.x;
        let dz = target_z - p.z;
        let d = dx.hypot(dz);
        let next = plan.step_toward([p.x, p.y, p.z], [target_x, target_z]);
        let step = if let Some([x, y, z]) = next {
            mob.position.x = x;
            mob.position.z = z;
            mob.position.y += (y - mob.position.y) * 0.4;
            (x - p.x).hypot(z - p.z)
        } else {
            0.0
        };
        let facing = if d > 0.02 {
            (dz.atan2(dx).to_degrees() - 90.0) as f32
        } else {
            picture.anchor_yaw
        };
        let turn = (facing - mob.body_yaw + 180.0).rem_euclid(360.0) - 180.0;
        mob.body_yaw += turn.clamp(-18.0, 18.0);
        mob.yaw = mob.body_yaw;
        let speed = (step * 4.0).min(1.0) as f32;
        mob.limb_speed += (speed - mob.limb_speed) * 0.4;
        mob.limb_position += mob.limb_speed;
    }
    let target =
        mob.body_yaw + living_horizon::motion::glance(seed, tick.wrapping_add(seed % 4000)) * away;
    mob.head_yaw = living_horizon::motion::approach_degrees(mob.head_yaw, target);
    mob.head_pitch *= 0.85;
}

const SHARED_MOBS: &[&str] = &[
    "horse",
    "donkey",
    "mule",
    "llama",
    "camel",
    "cow",
    "mooshroom",
    "pig",
    "sheep",
    "chicken",
    "rabbit",
    "goat",
    "cat",
    "wolf",
    "fox",
    "parrot",
    "panda",
    "polar_bear",
    "turtle",
    "axolotl",
    "frog",
    "armadillo",
    "sniffer",
    "bee",
    "ocelot",
    "happy_ghast",
    "strider",
    "villager",
    "iron_golem",
    "snow_golem",
    "allay",
];

fn uuid_words(id: u128) -> [i32; 4] {
    let b = id.to_be_bytes();
    std::array::from_fn(|i| i32::from_be_bytes(b[4 * i..4 * i + 4].try_into().unwrap()))
}

fn update_shared(game: &Game<'_>, state: &mut State) {
    for report in living_horizon::take_reports() {
        let report = match report {
            living_horizon::Report::Mobs(report) => report,
            living_horizon::Report::Players(report) => {
                update_players(game, state, report);
                continue;
            }
        };
        if report.dimension != state.world.1 {
            continue;
        }
        // A report only asserts absence inside its advertised coverage circle.
        let ids: HashSet<_> = report.mobs.iter().map(|mob| uuid_words(mob.id)).collect();
        let [x, z] = report.center;
        let radius2 = report.radius.max(0.0).powi(2);
        state.shared.retain(|id, picture| {
            let p = picture.mob.position;
            ids.contains(id)
                || report.radius < 0.0
                || (p.x - x).powi(2) + (p.z - z).powi(2) > radius2
        });
        for entry in report.mobs.into_iter().take(2048) {
            if entry.dimension != state.world.1 {
                continue;
            }
            let Some(name) = usize::try_from(entry.kind)
                .ok()
                .and_then(|n| n.checked_sub(1))
                .and_then(|n| SHARED_MOBS.get(n))
            else {
                continue;
            };
            let Some(kind) = game
                .res
                .mob_types()
                .get(&format!("minecraft:{name}"))
                .cloned()
            else {
                continue;
            };
            let [x, y, z] = entry.position;
            let mut mob = Mob::new_remote(0, kind, horizon_core::geometry::Vec3::new(x, y, z), 0.0);
            if entry.baby {
                mob.extra.age = -24000;
            }
            match *name {
                "sheep" => mob.extra.color = entry.variant as u8,
                "horse" => {
                    mob.extra.variant = entry.variant as u8;
                    mob.extra.variant2 = (entry.variant >> 8) as u8;
                }
                "llama" | "axolotl" | "parrot" | "rabbit" => {
                    mob.extra.variant = entry.variant as u8
                }
                _ => {}
            }
            let id = uuid_words(entry.id);
            let previous = state
                .shared
                .get(&id)
                .filter(|p| p.plan.is_some())
                .or_else(|| state.memories.get(&id))
                .or_else(|| state.shared.get(&id));
            let mut plan = None;
            let mut anchor_yaw = mob.body_yaw;
            if let Some(previous) = previous {
                mob.age = previous.mob.age;
                mob.head_yaw = previous.mob.head_yaw;
                mob.previous_head_yaw = previous.mob.previous_head_yaw;
                mob.head_pitch = previous.mob.head_pitch;
                mob.previous_head_pitch = previous.mob.previous_head_pitch;
                plan = previous
                    .plan
                    .as_ref()
                    .filter(|plan| {
                        let a = plan.origin();
                        (a[0] - x).hypot(a[2] - z) < 0.75 && (a[1] - y).abs() < 0.5
                    })
                    .cloned();
                if plan.is_some() {
                    mob.position = previous.mob.position;
                    mob.previous = previous.mob.previous;
                    mob.body_yaw = previous.mob.body_yaw;
                    mob.previous_body_yaw = previous.mob.previous_body_yaw;
                    mob.yaw = previous.mob.yaw;
                    mob.previous_yaw = previous.mob.previous_yaw;
                    mob.limb_position = previous.mob.limb_position;
                    mob.limb_speed = previous.mob.limb_speed;
                    mob.previous_limb_speed = previous.mob.previous_limb_speed;
                    anchor_yaw = previous.anchor_yaw;
                }
            }
            state.shared.insert(
                id,
                Picture {
                    anchor_yaw,
                    mob,
                    light: 240,
                    plan,
                },
            );
        }
        if state.shared.len() > 2048 {
            if let Some(player) = &game.player {
                let mut entries: Vec<_> = state.shared.drain().collect();
                entries.sort_by(|(_, a), (_, b)| {
                    let dist = |p: &Picture| {
                        (p.mob.position.x - player.position.x).powi(2)
                            + (p.mob.position.z - player.position.z).powi(2)
                    };
                    dist(a).total_cmp(&dist(b))
                });
                state.shared.extend(entries.into_iter().take(2048));
            }
        }
    }
}

fn update_players(game: &Game<'_>, state: &mut State, report: living_horizon::protocol::Players) {
    let offline = report.offline;
    if !offline {
        state.last_player_news = Some(state.tick);
    }
    let players = if offline {
        let Some((index, count)) = report.part else {
            return;
        };
        let Some(players) = state.offline_pages.push(index, count, report.players) else {
            return;
        };
        players
    } else {
        report.players
    };
    let Some(kind) = game.res.player_type().clone() else {
        return;
    };
    let own_name = game
        .remote
        .as_ref()
        .map(|remote| remote.profile_name.as_str());
    let mut pictures = HashMap::new();
    for player in players.into_iter().take(2048) {
        if player.dimension != state.world.1 || own_name == Some(player.name.as_str()) {
            continue;
        }
        let [x, y, z] = player.position;
        let mut mob = Mob::new_remote(
            0,
            kind.clone(),
            horizon_core::geometry::Vec3::new(x, y, z),
            player.yaw,
        );
        mob.yaw = player.yaw;
        mob.previous_yaw = player.yaw;
        mob.body_yaw = player.yaw;
        mob.previous_body_yaw = player.yaw;
        // A skin already seen in the live world remains usable from its atlas.
        mob.skin = game
            .mobs
            .iter()
            .find(|m| game.remote_player_name(m.id) == Some(player.name.as_str()))
            .and_then(|m| m.skin.clone());
        pictures.insert(
            player.name,
            Picture {
                anchor_yaw: mob.body_yaw,
                mob,
                light: 240,
                plan: None,
            },
        );
    }
    if offline {
        state.offline_players = pictures;
    } else {
        state.online_players = pictures;
    }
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
        let active = state
            .last_player_news
            .is_some_and(|last| state.tick.saturating_sub(last) < 60);
        let mut hidden = live.clone();
        if active {
            hidden.extend(state.shared.keys().copied());
        }
        let shared = state
            .shared
            .iter()
            .filter(|(id, _)| active && !live.contains(*id))
            .map(|(_, p)| p);
        let mut visible: Vec<_> = shared
            .chain(state.memories.distant(&hidden))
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
        let live_names: HashSet<_> = game
            .mobs
            .iter()
            .filter_map(|m| game.remote_player_name(m.id))
            .collect();
        let players = state
            .online_players
            .iter()
            .chain(
                state
                    .offline_players
                    .iter()
                    .filter(|(name, _)| !state.online_players.contains_key(*name)),
            )
            .filter(|(name, _)| active && !live_names.contains(name.as_str()))
            .map(|(_, picture)| (&picture.mob, picture.light))
            .take(256);
        for (mob, light) in visible
            .into_iter()
            .take(512)
            .map(|(_, mob, light)| (mob, light))
            .chain(players)
        {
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
