// Visual copies of last-seen mobs. They never enter the world's entity list.
use crate::game::Game;
use horizon_client::mobs::Mob;
use living_horizon::memory::Memories;
use std::cell::{Cell,RefCell};
use std::collections::{HashMap, HashSet};

#[derive(Clone)]
struct Picture {
    mob: Mob,
    light: u32,
    plan: Option<living_horizon::paths::Plan>,
    anchor_yaw: f32,
    anchor_head: f32,
    anchor_pitch: f32,
    nbt: Option<Vec<u8>>,
    seen_at_ms: u64,
}

#[derive(Clone)]
struct BoatPicture {
    kind: living_horizon::boats::Kind,
    position: [f64; 3],
    yaw: f32,
    light: u32,
    underwater: bool,
}

#[derive(Clone)]
struct PlayerMount {
    kind: MountKind,
    vehicle: Option<[i32; 4]>,
    seat: [f64; 3],
    yaw: f32,
    rider_yaw: f32,
}

#[derive(Clone)]
enum MountKind {
    Cart,
    Boat(living_horizon::boats::Kind),
    Mob(Mob),
}

#[derive(Clone)]
struct FarPlayer {
    remembered: bool,
    mob: Mob,
    light: u32,
    motion: living_horizon::player_motion::Motion,
    textures: Option<horizon_client::skins::Textures>,
    mount: Option<PlayerMount>,
    mount_life: Option<living_horizon::mounted::GroundMount>,
    air_life: Option<living_horizon::mounted::AirMount>,
    resting: Option<living_horizon::resting::Resting>,
    reported_riding: bool,
    guard: Option<Guard>,
    strike: Option<Strike>,
    gaze: Option<([f64; 3], u64)>,
    fishing: Option<Fishing>,
    fuses: living_horizon::blast::Tracker,
    flight: Option<FlightState>,
}

#[derive(Clone)]
struct FlightState {
    flight: living_horizon::blast::Flight,
    landed: bool,
    route: Vec<[f64;3]>,
    cursor: usize,
    failed: bool,
}

enum FishEffect { Splash([f64; 3], u32), Wake([f64; 3]) }

#[derive(Clone)]
struct Fishing {
    spot: [i32; 3],
    water: [f64; 3],
    side: [i32; 2],
    route: Vec<[f64; 3]>,
    cursor: usize,
    until: u64,
    bite: i32,
    cast: bool,
    held: Option<horizon_items::items::ItemStack>,
}

#[derive(Clone)]
struct Strike {
    until: u64,
    from: [f64; 3],
    held_off: Option<horizon_items::items::ItemStack>,
}

#[derive(Clone)]
struct Guard {
    state: living_horizon::resting::GuardState,
    held: [Option<horizon_items::items::ItemStack>; 2],
    retreat: Vec<[f64; 3]>,
    cursor: usize,
    retry: u64,
}

#[derive(Clone)]
struct SeenPlayer {
    hidden_model_parts: u8,
    record: living_horizon::protocol::Player,
    skin: Option<String>,
    slim: bool,
    cape: Option<String>,
    equipment: horizon_items::equipment::Equipment,
    textures: Option<horizon_client::skins::Textures>,
    mount: Option<SeenMount>,
}

#[derive(Clone)]
struct SeenMount {
    kind: String,
    position: [f64; 3],
    yaw: f32,
    uuid: Option<[i32; 4]>,
    mob: Option<Mob>,
    raw: Option<horizon_core::nbt::Tag>,
}

struct LongSurvey {
    owner: String,
    anchor: [f64; 3],
    night: bool,
    radius: i32,
    ground: living_horizon::survey::Survey,
    targets: Vec<[i32; 3]>,
    covers: Vec<[i32; 3]>,
    seeking_cover: bool,
    seeking_warm: bool,
    hearths: Vec<([i32; 3], [i32; 3])>,
    seeking_fish: bool,
    shores: Vec<([i32; 3], [i32; 2], [f64; 3])>,
    chat_target: Option<[i32; 3]>,
    chat_spots: Vec<[i32; 3]>,
    return_target: Option<[i32;3]>,
}

struct UfoScene { animation:living_horizon::ufo::Ufo, cow:Mob }
struct HerobrineScene { animation: living_horizon::herobrine::Herobrine, mob: Mob }
struct HerobrineSearch { job: living_horizon::SightJob, positions:Vec<[f64;3]>, eye:[f64;3], started:u64 }
struct GhostSearch { job:living_horizon::SightJob, figures:Vec<living_horizon::ghost::Ghost>, eye:[f64;3], started:u64 }
struct WaverSearch { points:Vec<[f64;3]>, visible:Vec<bool>, far:Vec<usize>, cursor:usize, job:Option<living_horizon::SightJob>, eye:[f64;3], started:u64 }
struct ForestRoute {start:[f64;3],direction:[f64;2],heights:[f64;7],sight:[bool;7],distance:f64}
struct ForestSearch {routes:Vec<ForestRoute>,far:Vec<(usize,usize)>,cursor:usize,job:Option<living_horizon::SightJob>,eye:[f64;3],started:u64,walk:u32}
struct GhostBoatSearch {points:Vec<[f64;3]>,visible:Vec<bool>,far:Vec<usize>,cursor:usize,job:Option<living_horizon::SightJob>,eye:[f64;3],started:u64}
struct GhostVillagerSearch {points:Vec<[f64;3]>,visible:Vec<bool>,far:Vec<usize>,cursor:usize,job:Option<living_horizon::SightJob>,eye:[f64;3],started:u64}
struct SectLook {job:living_horizon::SightJob,people:Vec<(usize,[f64;3])>,eye:[f64;3],started:u64,generation:u64}
struct SectSearch {sites:Vec<SectSite>,visible:Vec<bool>,far:Vec<usize>,job:Option<living_horizon::SightJob>,eye:[f64;3],started:u64}
struct StatueSearch {points:Vec<[f64;3]>,visible:Vec<bool>,far:Vec<usize>,job:Option<living_horizon::SightJob>,eye:[f64;3],started:u64,generation:u64,moving:bool}
struct WatcherSearch {points:Vec<[f64;3]>,visible:Vec<bool>,far:Vec<usize>,job:Option<living_horizon::SightJob>,eye:[f64;3],started:u64}
struct GliderScene {animation:living_horizon::glider::Glider,mob:Mob}
struct GliderSearch {start:[f64;3],end:[f64;3],finish:[f64;3],visible:[bool;5],far:Vec<usize>,job:Option<living_horizon::SightJob>,eye:[f64;3],started:u64}
struct SeaSite {position:[f64;3],direction:[f64;2]}
struct SeaSearch {sites:Vec<SeaSite>,visible:Vec<bool>,far:Vec<usize>,job:Option<living_horizon::SightJob>,eye:[f64;3],started:u64}
struct PetScene {animation:living_horizon::lost_pet::Pet,mob:Mob}
struct PetSearch {mob:Mob,points:Vec<[f64;3]>,visible:Vec<bool>,far:Vec<usize>,job:Option<living_horizon::SightJob>,eye:[f64;3],started:u64}
struct PetLook {job:living_horizon::SightJob,eye:[f64;3],target:[f64;3],started:u64}
struct HerdLook {job:living_horizon::SightJob,eye:[f64;3],target:[f64;3],started:u64}
struct HerdSearch {candidates:Vec<living_horizon::herd::Candidate>,far:Vec<usize>,job:Option<living_horizon::SightJob>,eye:[f64;3],started:u64}
struct LanternSearch {villages:Vec<[f64;3]>,visible:Vec<bool>,far:Vec<usize>,job:Option<living_horizon::SightJob>,eye:[f64;3],started:u64,all:bool,each:usize}
struct State {
    world: (std::path::PathBuf, String, i64, String),
    journal: Option<std::path::PathBuf>,
    journal_blocked: bool,
    had_revision: bool,
    save_job: Option<std::thread::JoinHandle<std::io::Result<bool>>>,
    tick: u64,
    calendar: Option<living_horizon::calendar::Store>,
    ufo: Option<UfoScene>,
    pass: Option<living_horizon::saucer_pass::Pass>,
    pass_idle:u32,
    ghost:Option<living_horizon::ghost::Ghost>,
    ghost_search:Option<GhostSearch>,
    ghost_daily:living_horizon::daily::Daily,
    herobrine: Option<HerobrineScene>,
    herobrine_search: Option<HerobrineSearch>,
    herobrine_daily: living_horizon::daily::Daily,
    waver: Option<living_horizon::waver::Waver>,
    waver_daily: living_horizon::daily::Daily,
    waver_search: Option<WaverSearch>,
    bigfoot:Option<living_horizon::bigfoot::Bigfoot>,
    forest_search:Option<ForestSearch>,
    bigfoot_idle:u32,
    ghost_boat:Option<living_horizon::ghost_boat::GhostBoat>,
    ghost_boat_search:Option<GhostBoatSearch>,
    ghost_boat_idle:u32,
    ghost_villager:Option<living_horizon::ghost_villager::GhostVillager>,
    ghost_villager_search:Option<GhostVillagerSearch>,
    ghost_villager_idle:u32,
    sect:Option<living_horizon::sect::Sect>,
    sect_search:Option<SectSearch>,
    sect_look:Option<SectLook>,
    sect_generation:u64,
    sect_idle:u32,
    statue:Option<living_horizon::statue::Statue>,
    statue_search:Option<StatueSearch>,
    statue_idle:u32,statue_generation:u64,statue_look:usize,
    watcher:Option<living_horizon::watcher::Watcher>,watcher_search:Option<WatcherSearch>,watcher_session:living_horizon::watcher::Session,watcher_skin:u8,
    glider:Option<GliderScene>,glider_search:Option<GliderSearch>,glider_idle:u32,
    lanterns:Option<living_horizon::lanterns::Lanterns>,lanterns_search:Option<LanternSearch>,lanterns_idle:u32,
    sea:Option<living_horizon::sea_creature::SeaCreature>,sea_search:Option<SeaSearch>,sea_idle:u32,
    lost_pet:Option<PetScene>,pet_search:Option<PetSearch>,pet_look:Option<PetLook>,pet_idle:u32,
    herd:Option<living_horizon::herd::Herd>,herd_search:Option<HerdSearch>,herd_look:Option<HerdLook>,herd_idle:u32,
    ufo_idle:u32,
    ufo_random:u64,
    sky: living_horizon::birds::Sky,
    pigeons: living_horizon::pigeons::Pigeons,
    gulls: living_horizon::gulls::Gulls,
    perchers: living_horizon::perchers::Perchers,
    bats: living_horizon::bats::Bats,
    bat_mobs: HashMap<u64,Mob>,
    parrot_mobs: HashMap<u64,Mob>,
    last_player_news: Option<u64>,
    path_retry: HashMap<[i32; 4], u64>,
    memories: Memories<[i32; 4], Picture>,
    boat_memories: Memories<[i32; 4], BoatPicture>,
    shared_boats: HashMap<[i32; 4], BoatPicture>,
    shared: HashMap<[i32; 4], Picture>,
    departed: HashMap<[i32; 4], u64>,
    online_players: HashMap<String, FarPlayer>,
    offline_players: HashMap<String, FarPlayer>,
    offline_book: living_horizon::offline_store::Book,
    appearances: living_horizon::appearances::Cache,
    presence: living_horizon::presence::Presence<SeenPlayer>,
    offline_journal: Option<std::path::PathBuf>,
    offline_blocked: bool,
    offline_dirty: bool,
    offline_save_job: Option<std::thread::JoinHandle<std::io::Result<bool>>>,
    offline_pages: living_horizon::pages::Pages<living_horizon::protocol::Player>,
    chats: living_horizon::chat::Book,
    survey_queue: living_horizon::survey::Queue,
    survey_job: Option<LongSurvey>,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
    static STATUE_NEXT_LOOK: Cell<usize> = const { Cell::new(0) };
}

pub(super) fn clear() {
    STATE.with(|state| {
        if let Some(mut old) = state.borrow_mut().take() {
            persist(&mut old, true);
        }
    });
    living_horizon::clear_reports();
}

impl State {
    fn forget_mob(&mut self, id: &[i32; 4]) {
        self.memories.forget(id);
        self.shared.remove(id);
        self.path_retry.remove(id);
        // The next mob report can already be in flight when the mob dies.
        self.departed.insert(*id, self.tick);
    }
}

fn observable(game: &Game<'_>, p: horizon_core::geometry::Vec3) -> bool {
    game.player.as_ref().is_some_and(|viewer| {
        (p.x - viewer.position.x).powi(2) + (p.z - viewer.position.z).powi(2) < 48.0 * 48.0
            && game.world.is_loaded_at(p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32)
    })
}

// A death and removal can arrive between two client ticks. Inspect the mob
// before Horizon drops its UUID. Losing tracking at a distance is not a death.
pub(super) fn removing(game: &Game<'_>, ids: &[i32]) {
    STATE.with_borrow_mut(|state| {
        let Some(state) = state else { return };
        for &id in ids {
            let id = id as u32;
            if let Some(mob) = game.mob_by_id(id)
                && &*mob.kind.id != "minecraft:player"
                && (!mob.alive() || observable(game, mob.position))
                && let Some(uuid) = game.persist.uuids.get(&id)
            {
                state.forget_mob(uuid);
            }
        }
    });
}

pub(super) fn observe(game: &mut Game<'_>) {
    if game.pending_save.is_some() {
        clear();
        return;
    }
    let Some(viewer) = game
        .player
        .as_ref()
        .filter(|_| game.title.is_none())
        .map(|player| player.position)
    else {
        clear();
        return;
    };
    let dimension = game
        .remote
        .as_ref()
        .map_or_else(|| game.dim.id().to_owned(), |r| r.level.clone());
    let (seed, address) = game.remote.as_ref().map_or_else(
        || (0, String::new()),
        |r| (r.hashed_seed, r.session.address.clone()),
    );
    let world = (game.save.root.clone(), dimension, seed, address);
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        if state.as_ref().is_none_or(|s| s.world != world) {
            if let Some(mut old) = state.take() {
                persist(&mut old, true);
            }
            let journal = journal_path(game, &world.1);
            let calendar = journal_path(game, "livinghorizon:calendar").map(|p|p.with_file_name("calendar.lhjournal")).and_then(|path| {
                let mut random=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0,|t|t.as_nanos() as u64) ^ seed as u64;
                match living_horizon::calendar::Store::open(path,|n| {random=random.wrapping_add(0x9e3779b97f4a7c15);let mut z=random;z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9);z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb);((z^(z>>31)) % u64::from(n)) as u32}) {
                    Ok(store)=>Some(store),Err(error)=>{eprintln!("Living Horizon: calendar history unavailable: {error}");None}
                }
            });
            let mut fresh = State {
                journal,
                journal_blocked: false,
                had_revision: false,
                save_job: None,
                world,
                tick: 0,
                calendar,
                ufo:None,
                pass:None,
                pass_idle:0,
                ghost:None,
                ghost_search:None,
                ghost_daily:living_horizon::daily::Daily::new(3).unwrap(),
                herobrine:None,
                herobrine_search:None,
                herobrine_daily:living_horizon::daily::Daily::new(4).unwrap(),
                waver:None,
                waver_daily:living_horizon::daily::Daily::new(5).unwrap(),
                waver_search:None,
                bigfoot:None,
                forest_search:None,
                bigfoot_idle:0,
                ghost_boat:None,
                ghost_boat_search:None,
                ghost_boat_idle:0,
                ghost_villager:None,
                ghost_villager_search:None,
                ghost_villager_idle:0,
                sect:None,sect_search:None,sect_look:None,sect_generation:0,sect_idle:0,
                statue:None,statue_search:None,statue_idle:0,statue_generation:0,statue_look:2,
                watcher:None,watcher_search:None,watcher_session:Default::default(),watcher_skin:0,
                glider:None,glider_search:None,glider_idle:0,
                lanterns:None,lanterns_search:None,lanterns_idle:0,
                herd:None,herd_search:None,herd_look:None,herd_idle:0,
                lost_pet:None,pet_search:None,pet_look:None,pet_idle:0,
                sea:None,sea_search:None,sea_idle:0,
                ufo_idle:0,
                ufo_random:(seed as u64) ^ std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0,|t|t.as_nanos() as u64),
                sky: living_horizon::birds::Sky::new(seed as u64),
                pigeons: living_horizon::pigeons::Pigeons::new(seed as u64 ^ 0x706967656f6e),
                gulls: living_horizon::gulls::Gulls::new(seed as u64 ^ 0x67756c6c),
                perchers: living_horizon::perchers::Perchers::new(seed as u64 ^ 0x7065726368),
                bats: living_horizon::bats::Bats::new(seed as u64),
                bat_mobs: HashMap::new(),
                parrot_mobs: HashMap::new(),
                last_player_news: None,
                path_retry: HashMap::new(),
                memories: Memories::new(2048),
                boat_memories: Memories::new(2048),
                shared_boats: HashMap::new(),
                shared: HashMap::new(),
                departed: HashMap::new(),
                online_players: HashMap::new(),
                offline_players: HashMap::new(),
                offline_book: Default::default(),
                appearances: Default::default(),
                presence: Default::default(),
                offline_journal: journal_path(game, "livinghorizon:players").map(|p| p.with_file_name("players.lhjournal")),
                offline_blocked: false,
                offline_dirty: false,
                offline_save_job: None,
                offline_pages: Default::default(),
                chats: Default::default(),
                survey_queue: Default::default(),
                survey_job: None,
            };
            restore(game, &mut fresh);
            if game.on("mcui") && game.integrated.is_none() && living_horizon::offline_players_enabled() {
                fresh.appearances = living_horizon::appearances::Cache::open(fresh.offline_journal.as_deref());
            }
            restore_offline(game, &mut fresh);
            *state = Some(fresh);
        }
        let state = state.as_mut().unwrap();
        update_shared(game, state);
        // Invalidate both sources before animating copies or writing the journal.
        // The once-per-second snapshot below can miss an entire death animation.
        let mut live = HashSet::with_capacity(game.mobs.len());
        for mob in &game.mobs {
            let Some(id) = game.persist.uuids.get(&mob.id) else {
                continue;
            };
            live.insert(*id);
            if &*mob.kind.id == "minecraft:player" {
                continue;
            }
            if !mob.alive() || mob.is_invisible() {
                state.forget_mob(id);
            } else {
                state.departed.remove(id);
            }
        }
        if living_horizon::offline_players_enabled() && game.on("mcui")
            && let Some(remote) = game.remote.as_ref() {
            crate::game::remote::living_horizon_profiles::remember(remote, &mut state.appearances);
        }
        observe_player_presence(game, state);
        if !living_horizon::offline_players_enabled() {
            state.offline_players.clear();
        } else if state.offline_players.is_empty() && !state.offline_book.visible().is_empty() {
            rebuild_offline(game, state);
        }
        state.tick += 1;
        if let Some(calendar)=state.calendar.as_mut() {
            if let Err(error)=calendar.tick(state.world.1=="minecraft:overworld",!game.dark_outside()) {
                eprintln!("Living Horizon: could not save calendar history: {error}");state.calendar=None;
            }
        }
        if !living_horizon::sky_birds_enabled() {
            state.sky.clear();
            state.pigeons.clear();
            state.gulls.clear();
            state.perchers.clear();
            state.bats.clear();
            state.bat_mobs.clear(); state.parrot_mobs.clear();
        } else if state.world.1 == "minecraft:overworld" {
            let options = living_horizon::bird_options();
            state.sky.configure(options);
            let day = game.world.day_time.rem_euclid(24000);
            let raining = game.weather_levels(1.0).0 > 0.2;
            state.sky.tick(
                [viewer.x, viewer.y, viewer.z],
                game.player
                    .as_ref()
                    .map_or(1.62, |p| f64::from(p.dimensions.eye_height)),
                f64::from(game.dim.sea_level()),
                day < 12000,
                raining,
                options.distance,
            );
            if let Some(kind)=game.res.mob_types().get("minecraft:parrot").cloned() {
                let figures:Vec<_>=state.sky.birds().filter(|b|b.species==living_horizon::birds::Species::Parrot).collect();
                let live:HashSet<_>=figures.iter().map(|b|b.id).collect();
                state.parrot_mobs.retain(|id,_|live.contains(id));
                for b in figures {
                    let mob=state.parrot_mobs.entry(b.id).or_insert_with(|| Mob::new_remote(u32::MAX,kind.clone(),horizon_core::geometry::Vec3::new(b.position[0],b.position[1],b.position[2]),b.yaw));
                    mob.previous=horizon_core::geometry::Vec3::new(b.previous[0],b.previous[1],b.previous[2]);
                    mob.position=horizon_core::geometry::Vec3::new(b.position[0],b.position[1],b.position[2]);
                    mob.previous_yaw=mob.yaw; mob.yaw=b.yaw; mob.previous_body_yaw=mob.body_yaw; mob.body_yaw=b.yaw;
                    mob.extra.variant=b.variant; mob.extra.model_scale=b.span.max(0.001); mob.on_ground=false;
                    horizon_client::mobs::parrot::flap(mob);
                }
            } else { state.parrot_mobs.clear(); }
            let view_y=viewer.y.floor() as i32;
            let eye=game.player.as_ref().map_or(1.62,|p| f64::from(p.dimensions.eye_height));
            state.pigeons.tick([viewer.x,viewer.y,viewer.z],eye,options.distance,options.density,options.size,day<12000,raining,options.pigeons,
                |x,z|pigeon_building(game,x,z,view_y),|x,z|pigeon_perch(game,x,z,view_y));
            state.gulls.tick([viewer.x,viewer.y,viewer.z],eye,options.distance,options.density,options.size,day<12000,raining,options.gulls,
                |x,z|gull_coast(game,x,z,view_y),|x,z|pigeon_perch(game,x,z,view_y));
            state.perchers.tick([viewer.x,viewer.y,viewer.z],eye,options.distance,options.density,options.size,day<12000,raining,[options.robins,options.tits,options.ducks],
                |x,z|percher_habitat(game,x,z,view_y),|kind,x,z|percher_surface(game,kind,x,z,view_y));
            state.bats.tick([viewer.x,viewer.y,viewer.z],eye,day<12000,options.distance,options.density,options.bats,|x,z,y|bat_ceiling(game,x,z,y));
            if let Some(kind)=game.res.mob_types().get("minecraft:bat").cloned() {
                let figures:Vec<_>=state.bats.bats().collect();
                let live:HashSet<_>=figures.iter().map(|b|b.id).collect();
                state.bat_mobs.retain(|id,_|live.contains(id));
                for b in figures {
                    let mob=state.bat_mobs.entry(b.id).or_insert_with(|| Mob::new_remote(u32::MAX,kind.clone(),horizon_core::geometry::Vec3::new(b.position[0],b.position[1],b.position[2]),b.yaw));
                    mob.previous=horizon_core::geometry::Vec3::new(b.previous[0],b.previous[1],b.previous[2]);
                    mob.position=horizon_core::geometry::Vec3::new(b.position[0],b.position[1],b.position[2]);
                    mob.previous_yaw=mob.yaw; mob.yaw=b.yaw; mob.previous_body_yaw=mob.body_yaw; mob.body_yaw=b.yaw;
                    mob.extra.flag=b.resting; mob.extra.model_scale=b.scale.max(0.001); mob.age=b.age;
                    horizon_client::mobs::bat::setup_animation_states(mob);
                }
            } else { state.bat_mobs.clear(); }
        } else { state.sky.clear(); state.pigeons.clear(); state.gulls.clear(); state.perchers.clear(); state.bats.clear(); state.bat_mobs.clear(); state.parrot_mobs.clear(); }
        if state.tick % 100 == 0 {
            persist_offline(state, false);
        }
        if state.tick % 6000 == 0 {
            persist(state, false);
        }
        tick_sea(game,state,viewer);
        tick_lost_pet(game,state,viewer);
        tick_herd(game,state,viewer,&live);
        let held=state.herd.as_ref().map(|h|(h.ids.clone(),h.age()));
        let eye=game.aim().map(|(eye,_)|eye);
        for (id, picture) in state.memories.distant_mut(&live) {
            if let Some((ids,age))=&held {if ids.contains(id) {hold_herd(picture,eye,*age);continue;}}
            idle(picture, *id, state.tick, viewer, game.view_scale());
        }
        for (id, picture) in &mut state.shared {
            if !live.contains(id) {
                if let Some((ids,age))=&held {if ids.contains(id) {hold_herd(picture,eye,*age);continue;}}
                idle(picture, *id, state.tick, viewer, game.view_scale());
            }
        }
        tick_ufo(game,state,viewer,&live);
        tick_saucer_pass(game,state,viewer);
        tick_ghost(game,state,viewer);
        tick_herobrine(game,state,viewer);
        tick_waver(game,state,viewer);
        tick_bigfoot(game,state,viewer);
        tick_ghost_boat(game,state,viewer);
        tick_ghost_villager(game,state,viewer);
        tick_sect(game,state,viewer);
        tick_statue(game,state,viewer);
        tick_watcher(game,state,viewer);
        tick_glider(game,state,viewer);
        tick_lanterns(game,state,viewer);
        for (name, player) in &mut state.online_players {
            animate_player(player);
            resolve_skin(game, name, player, None);
        }
        let mut resting_budget = 2;
        // Rotate a bounded number of sight checks through the entire offline crowd.
        let mut guard_names: Vec<_> = state.offline_players.keys().cloned().collect();
        guard_names.sort_unstable();
        let count = guard_names.len();
        let mut guard_scan = HashSet::new();
        if count > 0 {
            let start = ((state.tick as usize).wrapping_mul(32)) % count;
            for i in 0..count.min(32) { guard_scan.insert(guard_names[(start + i) % count].clone()); }
        }
        // Pair only nearby available figures. A pair owns both figures during the walk and talk.
        let night = (12542..=23459).contains(&game.world.day_time.rem_euclid(24000));
        let chat_positions: HashMap<String,[f64;3]> = state.offline_players.iter().filter_map(|(name,p)| {
            let resting=p.resting.as_ref()?; let pos=p.motion.position; let viewer=game.player.as_ref()?;
            let dx=viewer.position.x-pos[0]; let dz=viewer.position.z-pos[2];
            (living_horizon::offline_life_enabled() && !night && !p.reported_riding && p.guard.is_none() && p.strike.is_none() && p.fishing.is_none() && p.flight.is_none() && resting.bed.is_none() && resting.shelter.is_none()
                && dx*dx+dz*dz < 48.*48. && game.world.is_loaded_at(pos[0].floor() as i32,pos[1].floor() as i32,pos[2].floor() as i32)).then(|| (name.clone(),pos))
        }).collect();
        state.chats.retain(state.tick, |name| chat_positions.get(name).copied());
        let mut names: Vec<_> = chat_positions.keys().cloned().collect(); names.sort_unstable();
        'callers: for caller in &names {
            let phase=caller.bytes().fold(0u64,|n,b|n.wrapping_mul(31).wrapping_add(u64::from(b)));
            if (state.tick+phase)%160 != 0 || ((phase ^ state.tick.wrapping_mul(0x9e3779b97f4a7c15)).wrapping_mul(0xbf58476d1ce4e5b9) >> 32) % 100 >= 8 || state.chats.partner(caller).is_some() { continue; }
            for listener in &names {
                if state.chats.begin(caller,listener,&chat_positions,state.tick,400+(phase%400)) {
                    for n in [caller,listener] {
                        if let Some(p)=state.offline_players.get_mut(n) {
                            if let Some(r)=&mut p.resting { r.visit=None; r.warm=None; r.warm_request=false; r.fish_request=false; r.forget_plan(); }
                            p.mob.extra.passenger=false;
                        }
                    }
                    state.survey_queue.request(caller); break 'callers;
                }
            }
        }
        state.survey_queue.retain(|name| !state.chats.partner(name).is_some_and(|p| p.listener == name) && living_horizon::offline_life_enabled()
            && state.offline_players.get(name).is_some_and(|p| {
                let Some(resting) = &p.resting else { return false; };
                let a = resting.anchor;
                let c = p.motion.position;
                !p.reported_riding && (p.guard.is_none() || p.flight.as_ref().is_some_and(|f| f.landed)) && p.strike.is_none() && game.world.is_loaded_at(a[0].floor() as i32, a[1].floor() as i32, a[2].floor() as i32)
                    && game.world.is_loaded_at(c[0].floor() as i32, c[1].floor() as i32, c[2].floor() as i32)
            }));
        if state.survey_job.as_ref().is_some_and(|job|
            state.survey_queue.next() != Some(job.owner.as_str())) {
            state.survey_job = None;
        }
        let mut claimed: HashSet<[i32; 3]> = state.offline_players.values()
            .filter_map(|p| p.resting.as_ref()?.bed.as_ref().map(|b| b.head)).collect();
        let mut warm_claimed: HashSet<[i32; 3]> = state.offline_players.values()
            .filter_map(|p| p.resting.as_ref()?.warm.as_ref().map(|w| w.spot)).collect();
        let mut fish_claimed: Vec<[i32; 3]> = state.offline_players.values().filter_map(|p| p.fishing.as_ref().map(|f| f.spot)).collect();
        let gazed = gaze_target(game, state);
        let active = state.last_player_news.is_some_and(|last| state.tick.saturating_sub(last) < 60);
        let visible: HashSet<*const FarPlayer> = selected_players(game,state,glam::DVec3::new(viewer.x,viewer.y,viewer.z),active).into_iter().map(|p| p as *const FarPlayer).collect();
        let creepers: Vec<_> = game.mobs.iter().filter(|m| m.kind.species == horizon_client::mobs::Species::Creeper && !m.removed).map(|m| living_horizon::blast::Creeper { id:m.id, position:[m.position.x,m.position.y,m.position.z],swell:m.swell,max_swell:m.max_swell }).collect();
        let mut fish_effects = Vec::new();
        let mut env_effects = Vec::new();
        for (name, player) in &mut state.offline_players {
            let phase = name.bytes().fold(0u64, |n,b| n.wrapping_mul(31).wrapping_add(u64::from(b))) % 5;
            let scan = guard_scan.contains(name) && (count > 32 || (state.tick + phase) % 5 == 0);
            let position=player.motion.position;
            let near=game.player.as_ref().is_some_and(|p| (p.position.x-position[0]).powi(2)+(p.position.z-position[2]).powi(2)<64.*64.);
            let blast=if living_horizon::offline_life_enabled() && !player.reported_riding && player.flight.is_none() && near {
                let eye=horizon_core::geometry::Vec3::new(position[0],position[1]+player.mob.dims().2,position[2]);
                let world=game.mob_world_base(&[]);
                player.fuses.tick(position,&creepers,scan,|p| world.line_of_sight(eye,horizon_core::geometry::Vec3::new(p[0],p[1],p[2]))).into_iter().next()
            } else { player.fuses=Default::default(); None };
            tick_resting(game, name, player, state.tick, scan, blast, &mut resting_budget, &mut claimed, &mut warm_claimed, &mut fish_claimed, &mut fish_effects,
                state.chats.partner_mut(name), &chat_positions,
                &mut state.survey_queue, &mut state.survey_job);
            animate_player(player);
            if let Some(pair)=state.chats.partner(name) {
                if pair.arrived.is_some() && player.guard.is_none() && player.strike.is_none() {
                    let (nod,sway)=living_horizon::chat::pose(state.tick,pair.caller==*name);
                    player.mob.head_pitch += nod; player.mob.head_yaw += sway;
                }
            }
            let watched = gazed.as_ref().is_some_and(|(target, _)| target == name);
            if watched {
                player.gaze = Some((gazed.as_ref().unwrap().1, state.tick.saturating_add(30)));
            }
            if !living_horizon::offline_life_enabled() {
                player.gaze = None;
            }
            let talking = state.chats.partner(name).is_some_and(|pair| pair.listener == *name || pair.arrived.is_some());
            if let Some((eye, _until)) = player.gaze.filter(|(_, until)| state.tick < *until) {
                if talking { player.mob.extra.crouching = false; }
                else { respond_to_gaze(game, player, eye, watched); }
            } else {
                player.gaze = None;
                player.mob.extra.crouching = false;
            }
            if (state.tick+phase)%5 == 0 && env_effects.len()<128 && visible.contains(&(player as *const FarPlayer)) {
                if let Some(swirl)=environment_swirl(game,player) {
                    let mut random=state.tick ^ name.bytes().fold(0u64,|n,b|n.wrapping_mul(31).wrapping_add(u64::from(b)));
                    let mut sample=|| { random=random.wrapping_add(0x9e3779b97f4a7c15); let mut z=random; z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9); z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb); ((z^(z>>31))>>11) as f64 / ((1u64<<53) as f64) };
                    let p=player.motion.position;
                    for _ in 0..2 { env_effects.push(([p[0]+(sample()-0.5)*0.6,p[1]+sample()*1.8,p[2]+(sample()-0.5)*0.6],swirl.rgba())); }
                }
            }
            let saved = if player.remembered && game.on("mcui") {
                state.appearances.get(name)
            } else { None };
            resolve_skin(game, name, player, saved);
            if state.tick % 20 == 0 && std::env::var_os("MCR_VERIFY_GAMEPLAY").is_some() {
                let step = (position[0]-player.motion.position[0]).hypot(position[2]-player.motion.position[2]);
                eprintln!("Living Horizon: offline cached={} applied={} step={step:.3}",
                    saved.is_some(), saved.is_some_and(|a| player.mob.skin.as_ref() == Some(&a.location)));
            }
        }
        for (at,color) in env_effects { game.particles.add(&horizon_client::particles::ParticleOptions::colored(horizon_client::particles::ParticleType::EntityEffect,color),at,[0.;3]); }
        for effect in fish_effects {
            use horizon_client::particles::{ParticleOptions, ParticleType};
            match effect {
                FishEffect::Splash(at,count) => {
                    game.particles.send_particles(&ParticleOptions::simple(ParticleType::Splash), [at[0],at[1]+0.1,at[2]], [0.2,0.,0.2], 0.05, count);
                    game.particles.add(&ParticleOptions::simple(ParticleType::Bubble), [at[0],at[1]+0.05,at[2]], [0.,0.05,0.]);
                }
                FishEffect::Wake(at) => game.particles.add(&ParticleOptions::simple(ParticleType::Fishing), at, [0.,0.,0.]),
            }
        }
        if state.tick != 1 && state.tick % 20 != 0 {
            return;
        }
        // Bound these even when there is no position feed. Two publication
        // periods leave room for a delayed batch on a busy server.
        state.departed.retain(|_, seen| state.tick.saturating_sub(*seen) < 200);
        state.path_retry.retain(|_, until| *until > state.tick);
        let mut budget = 2;
        let seen_at_ms=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok().and_then(|d|u64::try_from(d.as_millis()).ok()).unwrap_or(0);
        let observations: Vec<_> = game
            .mobs
            .iter()
            .filter_map(|mob| {
                if mob.health <= 0.0 || mob.is_invisible() || &*mob.kind.id == "minecraft:player" {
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
                let riding = mob.extra.mount.is_some();
                let previous = state
                    .memories
                    .get(&id)
                    .and_then(|picture| picture.plan.as_ref());
                let plan = (!riding)
                    .then_some(previous)
                    .flatten()
                    .filter(|plan| {
                        let a = plan.origin();
                        (a[0] - mob.position.x).hypot(a[2] - mob.position.z) < 0.75
                            && (a[1] - mob.position.y).abs() < 0.5
                    })
                    .cloned()
                    .or_else(|| {
                        if riding
                            || budget == 0
                            || state
                                .path_retry
                                .get(&id)
                                .is_some_and(|until| *until > state.tick)
                        {
                            return None;
                        }
                        budget -= 1;
                        let plan = ground_plan(game, mob, id, false);
                        if plan.is_none() {
                            state.path_retry.insert(id, state.tick + 200);
                        } else {
                            state.path_retry.remove(&id);
                        }
                        plan
                    });
                let tag = horizon_client::entity_nbt::mob_to_nbt(
                    mob, id, game.persist.raw.get(&mob.id), Some(game.pack.assets.registry),
                    |other| game.persist.uuid_of(other),
                );
                let nbt = match horizon_core::nbt::write_network(&tag, horizon_core::nbt::Limits::saved()) {
                    Ok(bytes) if bytes.len() <= 262_144 => Some(bytes),
                    _ => { state.journal_blocked=true; eprintln!("Living Horizon: could not preserve mob appearance; leaving history untouched"); None }
                };
                Some((
                    id,
                    Picture {
                        mob: copy,
                        light: game.mob_packed_light(mob, 1.0),
                        plan,
                        anchor_yaw: mob.body_yaw,
                        anchor_head: mob.head_yaw,
                        anchor_pitch: mob.head_pitch,
                        nbt,
                        seen_at_ms,
                    },
                ))
            })
            .collect();
        state.memories.update(state.tick, observations, |picture| {
            observable(game, picture.mob.position)
        });
        let boats = game.boats.iter().filter_map(|boat| {
            let id = *game.persist.uuids.get(&boat.id)?;
            let kind = living_horizon::boats::Kind::from_entity_id(&boat.entity_type())?;
            let p = boat.position;
            let light = game.world.light(
                p.x.floor() as i32,
                (p.y + 0.3).floor() as i32,
                p.z.floor() as i32,
            );
            let packed = (u32::from(light >> 4) * 16) | ((u32::from(light & 15) * 16) << 8);
            Some((
                id,
                BoatPicture {
                    kind,
                    position: [p.x, p.y, p.z],
                    yaw: boat.yaw,
                    light: packed,
                    underwater: boat.under_water(),
                },
            ))
        });
        state.boat_memories.update(state.tick, boats, |picture| {
            let [x, y, z] = picture.position;
            (x - viewer.x).powi(2) + (z - viewer.z).powi(2) < 48.0 * 48.0
                && game
                    .world
                    .is_loaded_at(x.floor() as i32, y.floor() as i32, z.floor() as i32)
        });
    });
}

fn ufo_random(state:&mut State)->u64 {state.ufo_random=state.ufo_random.wrapping_add(0x9e3779b97f4a7c15);let mut z=state.ufo_random;z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9);z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb);z^(z>>31)}
fn ufo_ground(game:&Game<'_>,x:i32,z:i32,y:f64)->Option<f64> {
    if game.world.is_loaded_at(x,y.floor() as i32,z) {
        // MOTION_BLOCKING_NO_LEAVES: a canopy is not the ground beneath a cow.
        let top=game.rain_height(x,z);let lowest=(y.floor() as i32).saturating_sub(3);
        for by in (lowest..top).rev() {
            if !game.world.is_loaded_at(x,by,z) {return None;}
            let facts=game.res.facts().get(game.world.block(x,by,z));
            if facts.fluid!=horizon_items::blocks::Fluid::None {return None;}
            if game.res.items().block_in_tag("minecraft:leaves",facts.name.as_ref()) {continue;}
            if let Some(bounds)=game.block_collision_shape([x,by,z]).bounds() {let surface=f64::from(by)+bounds.max_position().y;return ((surface-y).abs()<=1.5).then_some(surface);}
        }
        return None;
    }
    let (state,top)=living_horizon::distant_ground(&game.save.root,game.dim.id(),game.remote.is_some() && game.integrated.is_none(),x,z,y,3)?;
    let facts=game.res.facts().get(horizon_world::registry::BlockStateId(state));
    (facts.full_collision && facts.fluid==horizon_items::blocks::Fluid::None && !game.res.items().block_in_tag("minecraft:leaves",facts.name.as_ref()) && (f64::from(top)-y).abs()<=1.5).then_some(f64::from(top))
}
// These are display copies only: the live entity list is never changed.
fn update_pet_mob(mob:&mut Mob,frame:living_horizon::lost_pet::Frame) {
    let p=frame.position;let old=frame.previous;mob.position=horizon_core::geometry::Vec3::new(p[0],p[1],p[2]);mob.previous=horizon_core::geometry::Vec3::new(old[0],old[1],old[2]);mob.previous_yaw=frame.previous_yaw;mob.previous_body_yaw=frame.previous_yaw;mob.previous_head_yaw=frame.previous_head;mob.yaw=frame.yaw;mob.body_yaw=frame.yaw;mob.head_yaw=frame.head;
    horizon_client::mobs::tame::restore_sitting(mob,!frame.running);mob.previous_limb_speed=mob.limb_speed;let target=if frame.running {1.}else{0.};mob.limb_speed+=(target-mob.limb_speed)*0.4;mob.limb_position+=mob.limb_speed;mob.age=frame.age;
}
/// A biome at a known loaded or full-resolution distant column, never guessed.
fn sea_biome(game:&Game<'_>,x:i32,z:i32,hint:f64)->Option<String> {
    if game.world.is_loaded_at(x,hint.floor() as i32,z){let chunk=game.world.chunks.get(&(x>>4,z>>4))?;return Some(game.res.biomes().get(chunk.biome(x,hint.floor() as i32,z)).name.to_string());}
    let remote=game.remote.is_some() && game.integrated.is_none();let biome=living_horizon::distant_water_biome(&game.save.root,game.dim.id(),remote,x,z).map(|p|p.2).or_else(||living_horizon::distant_surface(&game.save.root,game.dim.id(),remote,x,z).map(|p|p.2))?;Some(game.res.biomes().get(biome).name.to_string())
}
fn tick_sea(game:&Game<'_>,state:&mut State,viewer:horizon_core::geometry::Vec3) {
    if !living_horizon::easter_eggs_enabled() || state.world.1!="minecraft:overworld" {state.sea=None;if state.sea_search.as_ref().is_some_and(|s|s.job.as_ref().is_none_or(|j|j.is_finished())){state.sea_search=None;}return;}
    let v=[viewer.x,viewer.y,viewer.z];let Some((eye,_))=game.aim() else{return;};if let Some(sea)=state.sea.as_mut(){let p=sea.position(0.);if !sea.tick(v,scene_drawn(game,v,p)){state.sea=None;}return;}
    if let Some(mut search)=state.sea_search.take(){if let Some(job)=search.job.take(){if !job.is_finished(){search.job=Some(job);state.sea_search=Some(search);return;}let Ok(results)=job.join() else{return;};for (n,&i) in search.far.iter().enumerate(){search.visible[i]=results.get(n)==Some(&Some(true));}}
        if state.tick.saturating_sub(search.started)>400 || (0..3).map(|i|(eye[i]-search.eye[i]).powi(2)).sum::<f64>()>4. || !state.calendar.as_ref().is_some_and(|c|c.calendar.allows(17)){return;}
        let clear:Vec<_>=search.sites.iter().zip(&search.visible).filter_map(|(site,seen)|(*seen && scene_drawn(game,v,site.position) && ghost_sight(game,eye,[site.position[0],site.position[1]+1.,site.position[2]])).then_some(site)).collect();if clear.is_empty(){return;}let choice=(ufo_random(state) as usize)%clear.len();let site=clear[choice];let seed=ufo_random(state);let Some(sea)=living_horizon::sea_creature::SeaCreature::begin(site.position,site.direction,seed) else{return;};let roll=ufo_random(state) as u32;let Some(calendar)=state.calendar.as_mut() else{return;};if let Err(error)=calendar.shown(roll){eprintln!("Living Horizon: could not save calendar history: {error}");state.calendar=None;return;}state.sea=Some(sea);return;}
    state.sea_idle=state.sea_idle.saturating_add(1);if state.sea_idle<=6000 || state.lost_pet.is_some() || state.pet_search.is_some() || state.herd.is_some() || state.herd_search.is_some() || state.ufo.is_some() || state.pass.is_some() || state.ghost.is_some() || state.ghost_search.is_some() || state.herobrine.is_some() || state.herobrine_search.is_some() || state.waver.is_some() || state.waver_search.is_some() || state.bigfoot.is_some() || state.forest_search.is_some() || state.ghost_boat.is_some() || state.ghost_boat_search.is_some() || state.ghost_villager.is_some() || state.ghost_villager_search.is_some() || state.sect.is_some() || state.sect_search.is_some() || state.statue.is_some() || state.statue_search.is_some() || state.watcher.is_some() || state.watcher_search.is_some() || state.glider.is_some() || state.glider_search.is_some() || state.lanterns.is_some() || state.lanterns_search.is_some() || !state.calendar.as_ref().is_some_and(|c|c.calendar.allows(17)) || ufo_random(state)%72000!=0{return;}state.sea_idle=0;
    if ![(0,0),(96,0),(-96,0),(0,96),(0,-96)].iter().any(|(dx,dz)|sea_biome(game,v[0].floor() as i32+dx,v[2].floor() as i32+dz,v[1]).is_some_and(|b|living_horizon::sea_creature::ocean(&b))){return;}
    let reach=(f64::from(game.terrain_distance().max(0))*16.).min(350.);if reach<=100.{return;}let mut sites=Vec::new();let mut visible=Vec::new();let mut far=Vec::new();
    for _ in 0..84 {let a=scene_unit(state)*std::f64::consts::TAU;let distance=100.+scene_unit(state)*(reach-100.);let x=(v[0]-a.sin()*distance).floor() as i32;let z=(v[2]+a.cos()*distance).floor() as i32;let heading=scene_unit(state)*std::f64::consts::TAU;let direction=[-heading.sin(),heading.cos()];let Some(surface)=scene_water(game,x,z,v[1]) else{continue;};let Some(biome)=sea_biome(game,x,z,surface-1.) else{continue;};let offsets=[(0.,0.),(12.,0.),(-12.,0.),(0.,12.),(0.,-12.),(direction[0]*16.,direction[1]*16.),(direction[0]*30.,direction[1]*30.)];let columns=offsets.map(|(dx,dz)|scene_water(game,(f64::from(x)+dx).floor() as i32,(f64::from(z)+dz).floor() as i32,v[1]));let Some(y)=living_horizon::sea_creature::open_water(&biome,columns) else{continue;};let p=[f64::from(x)+0.5,y-0.12,f64::from(z)+0.5];if !scene_drawn(game,v,p)||!ghost_sight(game,eye,[p[0],y+1.,p[2]]) {continue;}let i=sites.len();sites.push(SeaSite{position:p,direction});let loaded=game.world.is_loaded_at(x,y.floor() as i32,z);visible.push(loaded);if !loaded{far.push(i);}}
    if sites.is_empty(){return;}let job=if far.is_empty(){None}else{let targets=far.iter().map(|&i|{let p=sites[i].position;[p[0],p[1]+1.12,p[2]]}).collect();let start=(f64::from(game.effective_render_distance().max(0))*16.-16.).max(2.);living_horizon::distant_sight(&game.save.root,game.dim.id(),game.remote.is_some() && game.integrated.is_none(),eye,targets,start,1.)};state.sea_search=Some(SeaSearch{sites,visible,far,job,eye,started:state.tick});
}
fn tick_lost_pet(game:&Game<'_>,state:&mut State,viewer:horizon_core::geometry::Vec3) {
    if !living_horizon::easter_eggs_enabled() || state.world.1!="minecraft:overworld" {state.lost_pet=None;state.pet_look=None;if state.pet_search.as_ref().is_some_and(|s|s.job.as_ref().is_none_or(|j|j.is_finished())){state.pet_search=None;}return;}
    let v=[viewer.x,viewer.y,viewer.z];let Some((eye,direction))=game.aim() else{return;};
    let turn=if state.lost_pet.is_some(){scene_unit(state)-0.5}else{0.};
    if let Some(scene)=state.lost_pet.as_mut(){let p=scene.animation.frame().position;let target=[p[0],p[1]+0.6,p[2]];let aimed=living_horizon::ghost::looked_at(eye,direction,target) && ghost_sight(game,eye,target);let loaded=game.world.is_loaded_at(p[0].floor() as i32,p[1].floor() as i32,p[2].floor() as i32);let mut visible=loaded;
        if let Some(look)=state.pet_look.take(){if look.job.is_finished(){if state.tick.saturating_sub(look.started)<=40 && (0..3).map(|i|(eye[i]-look.eye[i]).powi(2)).sum::<f64>()<4. && (0..3).map(|i|(target[i]-look.target[i]).powi(2)).sum::<f64>()<4. {visible=look.job.join().ok().is_some_and(|r|r.first()==Some(&Some(true)));}}else{state.pet_look=Some(look);}}
        if aimed && !loaded && state.pet_look.is_none(){let start=(f64::from(game.effective_render_distance().max(0))*16.-16.).max(2.);if let Some(job)=living_horizon::distant_sight(&game.save.root,game.dim.id(),game.remote.is_some() && game.integrated.is_none(),eye,vec![target],start,1.){state.pet_look=Some(PetLook{job,eye,target,started:state.tick});}}
        let hidden=loaded && !ghost_sight(game,eye,target);let active=scene.animation.tick(v,scene_drawn(game,v,p),!game.dark_outside(),aimed&&visible,hidden,turn,|x,z|{let xi=x.floor() as i32;let zi=z.floor() as i32;if game.world.is_loaded_at(xi,p[1].floor() as i32,zi){ghost_ground(game,xi,zi,p[1])}else{None}});if active{update_pet_mob(&mut scene.mob,scene.animation.frame());}else{state.lost_pet=None;state.pet_look=None;}return;}
    if let Some(mut search)=state.pet_search.take(){if let Some(job)=search.job.take(){if !job.is_finished(){search.job=Some(job);state.pet_search=Some(search);return;}let Ok(results)=job.join() else{return;};for (n,&i) in search.far.iter().enumerate(){search.visible[i]=results.get(n)==Some(&Some(true));}}
        if state.tick.saturating_sub(search.started)>400 || !game.dark_outside() || (0..3).map(|i|(eye[i]-search.eye[i]).powi(2)).sum::<f64>()>4. || !state.calendar.as_ref().is_some_and(|c|c.calendar.allows(16)){return;}
        let clear:Vec<_>=search.points.iter().zip(&search.visible).filter_map(|(p,seen)|(*seen && scene_drawn(game,v,*p) && ghost_sight(game,eye,[p[0],p[1]+0.6,p[2]])).then_some(*p)).collect();if clear.is_empty(){return;}let index=(ufo_random(state) as usize)%clear.len();let Some(animation)=living_horizon::lost_pet::Pet::begin(clear[index],v,false) else{return;};let mut mob=search.mob;mob.custom_name=None;mob.custom_name_text=None;mob.name_visible=false;mob.hurt_time=0;mob.death_time=0;update_pet_mob(&mut mob,animation.frame());let roll=ufo_random(state) as u32;let Some(calendar)=state.calendar.as_mut() else{return;};if let Err(error)=calendar.shown(roll){eprintln!("Living Horizon: could not save calendar history: {error}");state.calendar=None;return;}state.lost_pet=Some(PetScene{animation,mob});return;}
    state.pet_idle=state.pet_idle.saturating_add(1);if state.pet_idle<=6000 || state.sea.is_some() || state.sea_search.is_some() || !game.dark_outside() || state.herd.is_some() || state.herd_search.is_some() || state.ufo.is_some() || state.pass.is_some() || state.ghost.is_some() || state.ghost_search.is_some() || state.herobrine.is_some() || state.herobrine_search.is_some() || state.waver.is_some() || state.waver_search.is_some() || state.bigfoot.is_some() || state.forest_search.is_some() || state.ghost_boat.is_some() || state.ghost_boat_search.is_some() || state.ghost_villager.is_some() || state.ghost_villager_search.is_some() || state.sect.is_some() || state.sect_search.is_some() || state.statue.is_some() || state.statue_search.is_some() || state.watcher.is_some() || state.watcher_search.is_some() || state.glider.is_some() || state.glider_search.is_some() || state.lanterns.is_some() || state.lanterns_search.is_some() || !state.calendar.as_ref().is_some_and(|c|c.calendar.allows(16)) || ufo_random(state)%72000!=0{return;}state.pet_idle=0;
    let owner=game.remote.as_ref().map(|r|horizon_client::lan::playerdata::uuid_ints(r.profile)).or(game.level.player_uuid);let Some(owner)=owner else{return;};let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok().and_then(|d|u64::try_from(d.as_millis()).ok()).unwrap_or(0);
    let pets:Vec<_>=state.memories.iter().map(|(id,p)|living_horizon::lost_pet::Candidate{id:*id,owner:p.mob.extra.owner,seen_at_ms:p.seen_at_ms,pet:matches!(&*p.mob.kind.id,"minecraft:wolf"|"minecraft:cat")}).collect();let roll=ufo_random(state);let Some(id)=living_horizon::lost_pet::choose(&pets,owner,now,false,roll) else{return;};let Some(mob)=state.memories.get(&id).map(|p|p.mob.clone()) else{return;};let reach=(f64::from(game.terrain_distance().max(0))*16.).min(200.);if reach<=60.{return;}
    let mut points=Vec::new();let mut visible=Vec::new();let mut far=Vec::new();for _ in 0..40 {let angle=scene_unit(state)*std::f64::consts::TAU;let dist=60.+scene_unit(state)*(reach-60.);let x=(v[0]+angle.cos()*dist).floor() as i32;let z=(v[2]+angle.sin()*dist).floor() as i32;let Some(y)=ghost_ground(game,x,z,v[1]) else{continue;};let flat=[(1,0),(-1,0),(0,1),(0,-1)].iter().all(|(dx,dz)|ghost_ground(game,x+dx,z+dz,y).is_some_and(|h|(h-y).abs()<=1.));let p=[f64::from(x)+0.5,y,f64::from(z)+0.5];if !flat || !scene_drawn(game,v,p) || !ghost_sight(game,eye,[p[0],p[1]+0.6,p[2]]) {continue;}let i=points.len();points.push(p);let loaded=game.world.is_loaded_at(x,y.floor() as i32,z);visible.push(loaded);if !loaded{far.push(i);}}
    if points.is_empty(){return;}let job=if far.is_empty(){None}else{let targets=far.iter().map(|&i|{let p=points[i];[p[0],p[1]+0.6,p[2]]}).collect();let start=(f64::from(game.effective_render_distance().max(0))*16.-16.).max(2.);living_horizon::distant_sight(&game.save.root,game.dim.id(),game.remote.is_some() && game.integrated.is_none(),eye,targets,start,1.)};state.pet_search=Some(PetSearch{mob,points,visible,far,job,eye,started:state.tick});
}
fn herd_candidates(game:&Game<'_>,state:&State,viewer:[f64;3],live:&HashSet<[i32;4]>)->Vec<living_horizon::herd::Candidate> {
    if !living_horizon::figures().mobs {return Vec::new();}
    let active=state.last_player_news.is_some_and(|last|state.tick.saturating_sub(last)<60);
    let shared=state.shared.iter().filter(|(id,_)|active && !live.contains(*id));
    let memories=state.memories.iter().filter(|(id,_)|!live.contains(*id) && !(active && state.shared.contains_key(*id)));
    let claimed:HashSet<_>=state.online_players.values().chain(state.offline_players.values()).filter_map(|p|p.mount.as_ref().and_then(|m|m.vehicle)).collect();
    let limit=living_horizon::distances().mobs;
    shared.chain(memories).filter_map(|(id,picture)| {
        let mob=&picture.mob;let p=[mob.position.x,mob.position.y,mob.position.z];
        let distance=(0..3).map(|i|(p[i]-viewer[i]).powi(2)).sum::<f64>();
        let (w,h,_)=mob.dims();let handover=f64::from((w+h+w)/3.)*64.*game.view_scale();
        if mob.extra.passenger || claimed.contains(id) || distance<handover*handover || !living_horizon::distances::within(distance,limit) || !scene_drawn(game,viewer,p) || !living_horizon::herd::eligible(&mob.kind.id) {return None;}
        Some(living_horizon::herd::Candidate{id:*id,kind:mob.kind.id.to_string(),position:p,visible:false})
    }).collect()
}
fn hold_herd(picture:&mut Picture,eye:Option<[f64;3]>,age:u32) {
    let Some(eye)=eye else{return;};let mob=&mut picture.mob;let p=mob.position;let (_,height,_)=mob.dims();
    let Some((body,head,pitch))=living_horizon::herd::turn(mob.body_yaw,mob.head_yaw,mob.head_pitch,[p.x,p.y+f64::from(height)*0.8,p.z],eye,age) else{return;};
    mob.previous=mob.position;mob.previous_yaw=mob.yaw;mob.previous_body_yaw=mob.body_yaw;mob.previous_head_yaw=mob.head_yaw;mob.previous_head_pitch=mob.head_pitch;mob.previous_limb_speed=mob.limb_speed;
    mob.body_yaw=body;mob.yaw=body;mob.head_yaw=head;mob.head_pitch=pitch;mob.limb_speed*=0.6;mob.age=mob.age.wrapping_add(1);
}
fn tick_herd(game:&Game<'_>,state:&mut State,viewer:horizon_core::geometry::Vec3,live:&HashSet<[i32;4]>) {
    if !living_horizon::easter_eggs_enabled() || state.world.1!="minecraft:overworld" {state.herd=None;state.herd_look=None;if state.herd_search.as_ref().is_some_and(|s|s.job.as_ref().is_none_or(|j|j.is_finished())){state.herd_search=None;}return;}
    let v=[viewer.x,viewer.y,viewer.z];let Some((eye,direction))=game.aim() else{return;};
    if state.herd.is_none() && state.herd_search.is_none() {
        state.herd_idle=state.herd_idle.saturating_add(1);
        if state.herd_idle<=6000 || state.sea.is_some() || state.sea_search.is_some() || state.lost_pet.is_some() || state.pet_search.is_some() || state.ufo.is_some() || state.pass.is_some() || state.ghost.is_some() || state.ghost_search.is_some() || state.herobrine.is_some() || state.herobrine_search.is_some() || state.waver.is_some() || state.waver_search.is_some() || state.bigfoot.is_some() || state.forest_search.is_some() || state.ghost_boat.is_some() || state.ghost_boat_search.is_some() || state.ghost_villager.is_some() || state.ghost_villager_search.is_some() || state.sect.is_some() || state.sect_search.is_some() || state.statue.is_some() || state.statue_search.is_some() || state.watcher.is_some() || state.watcher_search.is_some() || state.glider.is_some() || state.glider_search.is_some() || state.lanterns.is_some() || state.lanterns_search.is_some() || !state.calendar.as_ref().is_some_and(|c|c.calendar.allows(15)) || ufo_random(state)%48000!=0 {return;}
        state.herd_idle=0;
    }
    let candidates=herd_candidates(game,state,v,live);
    if let Some(herd)=state.herd.as_mut(){let group:Vec<_>=candidates.iter().filter(|c|herd.ids.contains(&c.id)).collect();let count=group.len();let center=if count==0 {herd.center}else{std::array::from_fn(|i|group.iter().map(|c|c.position[i]).sum::<f64>()/count as f64)};let target=[center[0],center[1]+1.,center[2]];let aimed=living_horizon::ghost::looked_at(eye,direction,target) && ghost_sight(game,eye,target);let loaded=game.world.is_loaded_at(center[0].floor() as i32,center[1].floor() as i32,center[2].floor() as i32);let mut visible=loaded;
        if let Some(look)=state.herd_look.take(){if look.job.is_finished(){if state.tick.saturating_sub(look.started)<=40 && (0..3).map(|i|(eye[i]-look.eye[i]).powi(2)).sum::<f64>()<4. && (0..3).map(|i|(target[i]-look.target[i]).powi(2)).sum::<f64>()<4. {visible=look.job.join().ok().is_some_and(|r|r.first()==Some(&Some(true)));}}else{state.herd_look=Some(look);}}
        if aimed && !loaded && state.herd_look.is_none() {let start=(f64::from(game.effective_render_distance().max(0))*16.-16.).max(2.);if let Some(job)=living_horizon::distant_sight(&game.save.root,game.dim.id(),game.remote.is_some() && game.integrated.is_none(),eye,vec![target],start,1.){state.herd_look=Some(HerdLook{job,eye,target,started:state.tick});}}
        if !herd.tick(v,center,count,aimed&&visible,game.scoping()){state.herd=None;state.herd_look=None;}return;}
    if let Some(mut search)=state.herd_search.take(){if let Some(job)=search.job.take(){if !job.is_finished(){search.job=Some(job);state.herd_search=Some(search);return;}let Ok(results)=job.join() else{return;};for (n,&i) in search.far.iter().enumerate(){search.candidates[i].visible=results.get(n)==Some(&Some(true));}}
        if state.tick.saturating_sub(search.started)>400 || (0..3).map(|i|(eye[i]-search.eye[i]).powi(2)).sum::<f64>()>4. || !state.calendar.as_ref().is_some_and(|c|c.calendar.allows(15)){return;}
        // Drop candidates that disappeared or moved while the sight query was running.
        for old in &mut search.candidates {if !candidates.iter().any(|now|now.id==old.id && (0..3).map(|i|(now.position[i]-old.position[i]).powi(2)).sum::<f64>()<4.) {old.visible=false;}}
        let reach=f64::from(game.terrain_distance().max(0))*16.;let ids=living_horizon::herd::select(&search.candidates,v,reach);if ids.is_empty(){return;}
        let members:Vec<_>=candidates.iter().filter(|c|ids.contains(&c.id)).collect();if members.len()<3{return;}let center=std::array::from_fn(|i|members.iter().map(|c|c.position[i]).sum::<f64>()/members.len() as f64);
        let roll=ufo_random(state) as u32;let Some(herd)=living_horizon::herd::Herd::begin(ids,center,roll) else{return;};let roll=ufo_random(state) as u32;let Some(calendar)=state.calendar.as_mut() else{return;};if let Err(error)=calendar.shown(roll){eprintln!("Living Horizon: could not save calendar history: {error}");state.calendar=None;return;}state.herd=Some(herd);return;
    }
    let mut candidates=candidates;let mut far=Vec::new();let mut targets=Vec::new();
    for (i,c) in candidates.iter_mut().enumerate(){let target=[c.position[0],c.position[1]+1.,c.position[2]];if !ghost_sight(game,eye,target){continue;}let loaded=game.world.is_loaded_at(c.position[0].floor() as i32,c.position[1].floor() as i32,c.position[2].floor() as i32);if loaded{c.visible=true;}else{far.push(i);targets.push(target);}}
    if candidates.len()<3{return;}let job=if far.is_empty(){None}else{let start=(f64::from(game.effective_render_distance().max(0))*16.-16.).max(2.);living_horizon::distant_sight(&game.save.root,game.dim.id(),game.remote.is_some() && game.integrated.is_none(),eye,targets,start,1.)};state.herd_search=Some(HerdSearch{candidates,far,job,eye,started:state.tick});
}
fn tick_ufo(game:&Game<'_>,state:&mut State,viewer:horizon_core::geometry::Vec3,live:&HashSet<[i32;4]>) {
    if !living_horizon::easter_eggs_enabled() || state.world.1!="minecraft:overworld" {state.ufo=None;return;}
    let v=[viewer.x,viewer.y,viewer.z];
    if let Some(scene)=state.ufo.as_mut() {
        if !scene.animation.tick(v,1000.) {state.ufo=None;return;}
        let f=scene.animation.frame();scene.cow.previous=scene.cow.position;scene.cow.position=horizon_core::geometry::Vec3::new(f.ground[0],f.cow_y,f.ground[2]);
        scene.cow.previous_body_yaw=scene.cow.body_yaw;scene.cow.previous_head_yaw=scene.cow.head_yaw;
        if f.cow_y>f.ground[1] && f.cow_visible {scene.cow.body_yaw+=2.5;scene.cow.head_yaw=scene.cow.body_yaw;scene.cow.yaw=scene.cow.body_yaw;}scene.cow.age=scene.cow.age.saturating_add(1);return;
    }
    state.ufo_idle=state.ufo_idle.saturating_add(1);
    if state.ufo_idle<=1200 || state.sea.is_some() || state.sea_search.is_some() || state.lost_pet.is_some() || state.pet_search.is_some() || state.herd.is_some() || state.herd_search.is_some() || state.lanterns.is_some() || state.lanterns_search.is_some() || state.glider.is_some() || state.glider_search.is_some() || state.watcher.is_some() || state.watcher_search.is_some() || state.statue.is_some() || state.statue_search.is_some() || state.sect.is_some() || state.sect_search.is_some() || state.pass.is_some() || state.ghost_villager.is_some() || state.ghost_villager_search.is_some() || state.bigfoot.is_some() || state.forest_search.is_some() || state.ghost_boat.is_some() || state.ghost_boat_search.is_some() || !state.calendar.as_ref().is_some_and(|c|c.calendar.allows(1)) {return;}
    let chance=if game.dark_outside(){36000}else{108000};if ufo_random(state)%chance!=0 {return;}state.ufo_idle=0;
    let active=state.last_player_news.is_some_and(|last|state.tick.saturating_sub(last)<60);
    let shared=state.shared.iter().filter(|(id,_)|active && !live.contains(*id));
    let memories=state.memories.iter().filter(|(id,_)|!live.contains(*id) && !(active && state.shared.contains_key(*id)));
    let candidates:Vec<_>=shared.chain(memories).filter_map(|(id,p)| {let m=&p.mob;if &*m.kind.id!="minecraft:cow" || m.is_baby(){return None;}Some((living_horizon::ufo::Cow{id:*id,position:[m.position.x,m.position.y,m.position.z],adult:true},m.clone()))}).collect();
    let cows:Vec<_>=candidates.iter().map(|(cow,_)|*cow).collect();let limit=living_horizon::distances().mobs;let reach=if limit<=0. {400.}else{limit.min(400.)};
    let Some(chosen)=living_horizon::ufo::choose_cow(&cows,v,f64::from(game.yaw),false,reach,ufo_random(state)) else{return;};
    let Some((_,cow))=candidates.into_iter().find(|(c,_)|c.id==chosen.id) else{return;};
    let mut ground=None;for _ in 0..8 {let a=(ufo_random(state)>>11) as f64/((1u64<<53) as f64)*std::f64::consts::TAU;let gap=2.2+(ufo_random(state)>>11) as f64/((1u64<<53) as f64);let x=chosen.position[0]+a.sin()*gap;let z=chosen.position[2]+a.cos()*gap;if let Some(y)=ufo_ground(game,x.floor() as i32,z.floor() as i32,chosen.position[1]) {ground=Some([x,y,z]);break;}}
    let ground=ground.unwrap_or([chosen.position[0]+2.5,chosen.position[1],chosen.position[2]]);
    let angle=(ground[0]-v[0]).atan2(ground[2]-v[2]);let turn=ufo_random(state)&1==0;let Some(animation)=living_horizon::ufo::Ufo::begin(ground,angle,turn) else{return;};
    let roll=ufo_random(state) as u32;let Some(calendar)=state.calendar.as_mut() else{return;};if let Err(error)=calendar.shown(roll){eprintln!("Living Horizon: could not save calendar history: {error}");state.calendar=None;return;}state.ufo=Some(UfoScene{animation,cow});
}
fn scene_unit(state:&mut State)->f64 {(ufo_random(state)>>11) as f64/((1u64<<53) as f64)}
fn tick_saucer_pass(game:&Game<'_>,state:&mut State,viewer:horizon_core::geometry::Vec3) {
    if !living_horizon::easter_eggs_enabled() || state.world.1!="minecraft:overworld" {state.pass=None;return;}
    let v=[viewer.x,viewer.y,viewer.z];if let Some(pass)=state.pass.as_mut() {if !pass.tick(v,1000.) {state.pass=None;}return;}
    state.pass_idle=state.pass_idle.saturating_add(1);if state.pass_idle<=2400 || state.lanterns.is_some() || state.lanterns_search.is_some() || state.glider.is_some() || state.glider_search.is_some() || state.watcher.is_some() || state.watcher_search.is_some() || state.statue.is_some() || state.statue_search.is_some() || state.sect.is_some() || state.sect_search.is_some() || (state.sea.is_some() || state.sea_search.is_some() || state.lost_pet.is_some() || state.pet_search.is_some() || state.herd.is_some() || state.herd_search.is_some() || state.ufo.is_some()) || state.ghost_villager.is_some() || state.ghost_villager_search.is_some() || state.bigfoot.is_some() || state.forest_search.is_some() || state.ghost_boat.is_some() || state.ghost_boat_search.is_some() || !state.calendar.as_ref().is_some_and(|c|c.calendar.allows(2)) {return;}
    let chance=if game.dark_outside(){144000}else{432000};if ufo_random(state)%chance!=0 {return;}state.pass_idle=0;
    let look=scene_unit(state)*std::f64::consts::TAU;let ahead=200.+scene_unit(state)*200.;let side=if ufo_random(state)&1==0 {1.}else{-1.};let height=110.+scene_unit(state)*70.;
    let gaussian=(-2.*(1.-scene_unit(state)).ln()).sqrt()*(scene_unit(state)*std::f64::consts::TAU).cos();let stop=gaussian*60.;let hover=40+(ufo_random(state)%40) as u32;let turn=(if ufo_random(state)&1==0 {1.}else{-1.})*(0.4+scene_unit(state)*0.8);let up=0.08+scene_unit(state)*0.12;
    let Some(pass)=living_horizon::saucer_pass::Pass::begin(v,f64::from(game.dim.sea_level()),look,ahead,side,height,stop,hover,turn,up) else{return;};
    let roll=ufo_random(state) as u32;let Some(calendar)=state.calendar.as_mut() else{return;};if let Err(error)=calendar.shown(roll){eprintln!("Living Horizon: could not save calendar history: {error}");state.calendar=None;return;}state.pass=Some(pass);
}
/// A dry ground column from loaded chunks or full-resolution remembered DH terrain.
fn ghost_ground(game:&Game<'_>,x:i32,z:i32,hint:f64)->Option<f64> {
    if game.world.is_loaded_at(x,hint.floor() as i32,z) {
        let top=game.rain_height(x,z);let lowest=game.world.bottom_y();
        for by in (lowest..top).rev() {if !game.world.is_loaded_at(x,by,z) {return None;}let facts=game.res.facts().get(game.world.block(x,by,z));if facts.fluid!=horizon_items::blocks::Fluid::None{return None;}if game.res.items().block_in_tag("minecraft:leaves",facts.name.as_ref()){continue;}if let Some(bounds)=game.block_collision_shape([x,by,z]).bounds(){return Some(f64::from(by)+bounds.max_position().y);}}
        return None;
    }
    let (state,top,_)=living_horizon::distant_surface(&game.save.root,game.dim.id(),game.remote.is_some() && game.integrated.is_none(),x,z)?;let facts=game.res.facts().get(horizon_world::registry::BlockStateId(state));
    (facts.full_collision && facts.fluid==horizon_items::blocks::Fluid::None && !game.res.items().block_in_tag("minecraft:leaves",facts.name.as_ref())).then_some(f64::from(top))
}
/// A dry forest route column, ignoring loaded leaves, trunks and bamboo.
fn forest_ground(game:&Game<'_>,x:i32,z:i32,hint:f64)->Option<(f64,bool)> {
    if game.world.is_loaded_at(x,hint.floor() as i32,z) {
        let chunk=game.world.chunks.get(&(x>>4,z>>4))?;let top=game.rain_height(x,z);let mut skipped=0;
        for by in (game.world.bottom_y()..top).rev() {
            if !game.world.is_loaded_at(x,by,z){return None;}let facts=game.res.facts().get(game.world.block(x,by,z));let name=facts.name.as_ref();
            if facts.fluid!=horizon_items::blocks::Fluid::None{return None;}
            if game.res.items().block_in_tag("minecraft:leaves",name){continue;}
            if game.res.items().block_in_tag("minecraft:logs",name) || name=="minecraft:bamboo" {skipped+=1;if skipped>32{return None;}continue;}
            if let Some(bounds)=game.block_collision_shape([x,by,z]).bounds() {let biome=&game.res.biomes().get(chunk.biome(x,by,z)).name;return Some((f64::from(by)+bounds.max_position().y,living_horizon::bigfoot::forest(biome)));}
        }return None;
    }
    let (state,top,biome)=living_horizon::distant_surface(&game.save.root,game.dim.id(),game.remote.is_some() && game.integrated.is_none(),x,z)?;
    let facts=game.res.facts().get(horizon_world::registry::BlockStateId(state));let name=facts.name.as_ref();
    if !facts.full_collision || facts.fluid!=horizon_items::blocks::Fluid::None || game.res.items().block_in_tag("minecraft:leaves",name) || game.res.items().block_in_tag("minecraft:logs",name) || name=="minecraft:bamboo" {return None;}
    Some((f64::from(top),living_horizon::bigfoot::forest(&game.res.biomes().get(biome).name)))
}
fn ghost_sight(game:&Game<'_>,eye:[f64;3],point:[f64;3])->bool {
    let delta=[point[0]-eye[0],point[1]-eye[1],point[2]-eye[2]];let distance=(delta.iter().map(|n|n*n).sum::<f64>()).sqrt();if !distance.is_finite() || distance<=0. {return false;}let direction=delta.map(|n|n/distance);
    game.clip_ray(eye,direction,distance).is_none_or(|hit| (0..3).map(|i|(hit.point[i]-eye[i]).powi(2)).sum::<f64>().sqrt()>=distance-0.05)
}
fn scene_drawn(game:&Game<'_>,viewer:[f64;3],position:[f64;3])->bool {
    let across=(viewer[0]-position[0]).hypot(viewer[2]-position[2]);
    let near=f64::from(game.effective_render_distance().max(0))*16.;
    let far=f64::from(game.terrain_distance().max(0))*16.;
    let x=position[0].floor() as i32;let z=position[2].floor() as i32;
    let loaded=game.world.is_loaded_at(x,position[1].floor() as i32,z) && game.rain_height(x,z)>game.world.bottom_y();
    living_horizon::scene_range::drawn(across,near,far,loaded)
}
fn tick_ghost(game:&Game<'_>,state:&mut State,viewer:horizon_core::geometry::Vec3) {
    if !living_horizon::easter_eggs_enabled() || state.world.1!="minecraft:overworld" {state.ghost=None;if state.ghost_search.as_ref().is_some_and(|s|s.job.is_finished()){state.ghost_search=None;}return;}
    let v=[viewer.x,viewer.y,viewer.z];let Some((eye,direction))=game.aim() else{return;};
    if let Some(ghost)=state.ghost.as_mut() {
        let f=ghost.frame();let target=[f.position[0],f.position[1]+1.5,f.position[2]];let looked=living_horizon::ghost::looked_at(eye,direction,target) && ghost_sight(game,eye,target);
        let drawn=scene_drawn(game,v,f.position);
        let step=ghost.tick(v,|x,z,sampled| {let xi=x.floor() as i32;let zi=z.floor() as i32;if game.world.is_loaded_at(xi,sampled.floor() as i32,zi){ghost_ground(game,xi,zi,sampled)}else{Some(sampled)}},looked,drawn);
        if !step.active {state.ghost=None;}if step.newly_seen {let roll=ufo_random(state) as u32;if let Some(c)=state.calendar.as_mut() {if let Err(error)=c.daily_seen(3,roll){eprintln!("Living Horizon: could not save calendar history: {error}");state.calendar=None;state.ghost=None;}}}return;
    }
    if let Some(search)=state.ghost_search.as_ref() {
        if !search.job.is_finished(){return;}
        let search=state.ghost_search.take().unwrap();
        if state.tick.saturating_sub(search.started)>400 || !state.calendar.as_ref().is_some_and(|c|c.calendar.daily_due(3)) || (0..3).map(|i|(eye[i]-search.eye[i]).powi(2)).sum::<f64>()>4. {return;}
        let Ok(results)=search.job.join() else{return;};
        for (i,ghost) in search.figures.into_iter().enumerate() {let p=ghost.frame().position;
            if results.get(i)!=Some(&Some(true)) || !scene_drawn(game,v,p) || !ghost_sight(game,eye,[p[0],p[1]+1.4,p[2]]) {continue;}
            start_ghost(state,ghost);return;
        }return;
    }
    if state.sea.is_some() || state.sea_search.is_some() || state.lost_pet.is_some() || state.pet_search.is_some() || state.herd.is_some() || state.herd_search.is_some(){return;}
    let random=ufo_random(state) as u32;let Some(calendar)=state.calendar.as_ref() else{return;};if !state.ghost_daily.due(&calendar.calendar,random){return;}
    let far=320.;let walk=160+(ufo_random(state)%100) as u32;let length=f64::from(walk)*0.045;let mut figures=Vec::new();let mut targets=Vec::new();
    for _ in 0..40 {let bearing=scene_unit(state)*std::f64::consts::TAU;let distance=22.+scene_unit(state)*(far-22.);let x=v[0]-bearing.sin()*distance;let z=v[2]+bearing.cos()*distance;let angle=scene_unit(state)*std::f64::consts::TAU;let dir=[-angle.sin(),angle.cos()];let mut heights=[0.;5];let mut ok=true;
        for k in 0..5 {let xx=(x+dir[0]*length*k as f64/4.).floor() as i32;let zz=(z+dir[1]*length*k as f64/4.).floor() as i32;let Some(y)=ghost_ground(game,xx,zz,if k==0 {v[1]}else{heights[k-1]}) else{ok=false;break;};if k>0 && (y-heights[k-1]).abs()>3. {ok=false;break;}heights[k]=y;}
        if !ok || !scene_drawn(game,v,[x,heights[0],z]) || !ghost_sight(game,eye,[x,heights[0]+1.6,z]) {continue;}
        let phase=scene_unit(state)*std::f64::consts::TAU;let Some(ghost)=living_horizon::ghost::Ghost::begin([x,heights[0],z],dir,heights,walk,phase) else{continue;};
        if game.world.is_loaded_at(x.floor() as i32,heights[0].floor() as i32,z.floor() as i32){start_ghost(state,ghost);return;}
        figures.push(ghost);targets.push([x,heights[0]+1.6,z]);
    }
    if figures.is_empty(){return;}
    let start=(f64::from(game.effective_render_distance().max(0))*16.-16.).max(2.);
    if let Some(job)=living_horizon::distant_sight(&game.save.root,game.dim.id(),game.remote.is_some() && game.integrated.is_none(),eye,targets,start,1.) {state.ghost_search=Some(GhostSearch{job,figures,eye,started:state.tick});}

}
fn start_ghost(state:&mut State,ghost:living_horizon::ghost::Ghost) {
    let Some(c)=state.calendar.as_mut() else{return;};if let Err(error)=c.daily_came(3){eprintln!("Living Horizon: could not save calendar history: {error}");state.calendar=None;return;}state.ghost=Some(ghost);
}
fn tick_herobrine(game:&Game<'_>,state:&mut State,viewer:horizon_core::geometry::Vec3) {
    if !living_horizon::easter_eggs_enabled() || state.world.1 != "minecraft:overworld" {state.herobrine=None;if state.herobrine_search.as_ref().is_some_and(|s|s.job.is_finished()){state.herobrine_search=None;}return;}
    let v=[viewer.x,viewer.y,viewer.z]; let Some((eye,direction))=game.aim() else{return;};
    let terrain=f64::from(game.terrain_distance().max(0))*16.;
    if state.herobrine.is_some() {
        let roll=ufo_random(state) as u32;
        let scene=state.herobrine.as_mut().unwrap(); let f=scene.animation.frame();
        let target=[f.position[0],f.position[1]+1.6,f.position[2]];
        let looked=living_horizon::ghost::looked_at(eye,direction,target) && ghost_sight(game,eye,target);
        let drawn=scene_drawn(game,v,f.position);
        let step=scene.animation.tick(v,drawn,looked,roll); let f=scene.animation.frame();
        scene.mob.previous_yaw=f.previous_yaw;scene.mob.previous_body_yaw=f.previous_yaw;scene.mob.previous_head_yaw=f.previous_yaw;
        scene.mob.yaw=f.yaw;scene.mob.body_yaw=f.yaw;scene.mob.head_yaw=f.yaw;scene.mob.age=f.age;
        if !step.active {state.herobrine=None;}
        if step.newly_seen {let roll=ufo_random(state) as u32;if let Some(c)=state.calendar.as_mut() {if let Err(error)=c.daily_seen(4,roll){eprintln!("Living Horizon: could not save calendar history: {error}");state.calendar=None;state.herobrine=None;}}}
        return;
    }
    if let Some(search)=state.herobrine_search.as_ref() {
        if !search.job.is_finished(){return;}
        let search=state.herobrine_search.take().unwrap();
        if state.tick.saturating_sub(search.started)>400 || !state.calendar.as_ref().is_some_and(|c|c.calendar.daily_due(4)) || (0..3).map(|i|(eye[i]-search.eye[i]).powi(2)).sum::<f64>()>4. {return;}
        let Ok(results)=search.job.join() else{return;};
        for (i,p) in search.positions.into_iter().enumerate() {
            if results.get(i*2)!=Some(&Some(true)) || results.get(i*2+1)!=Some(&Some(true)) || !scene_drawn(game,v,p) || !ghost_sight(game,eye,[p[0],p[1]+1.6,p[2]]) || !ghost_sight(game,eye,[p[0],p[1]+0.6,p[2]]) {continue;}
            start_herobrine(game,state,v,p);return;
        }return;
    }
    if state.sea.is_some() || state.sea_search.is_some() || state.lost_pet.is_some() || state.pet_search.is_some() || state.herd.is_some() || state.herd_search.is_some(){return;}
    let random=ufo_random(state) as u32;let Some(calendar)=state.calendar.as_ref() else{return;};if !state.herobrine_daily.due(&calendar.calendar,random){return;}
    let far=terrain.min(400.);if far<=60. {return;}
    let mut positions=Vec::new();let mut targets=Vec::new();
    for _ in 0..48 {let angle=scene_unit(state)*std::f64::consts::TAU;let distance=60.+scene_unit(state)*(far-60.);let x=(v[0]-angle.sin()*distance).floor()+0.5;let z=(v[2]+angle.cos()*distance).floor()+0.5;
        let Some(y)=ghost_ground(game,x as i32,z as i32,v[1]) else{continue;};let p=[x,y,z];
        if !scene_drawn(game,v,p) || !ghost_sight(game,eye,[x,y+1.6,z]) || !ghost_sight(game,eye,[x,y+0.6,z]) {continue;}
        if game.world.is_loaded_at(x as i32,y.floor() as i32,z as i32) {start_herobrine(game,state,v,p);return;}
        positions.push(p);targets.push([x,y+1.6,z]);targets.push([x,y+0.6,z]);
    }
    if positions.is_empty(){return;}
    let start=(f64::from(game.effective_render_distance().max(0))*16.-16.).max(2.);
    if let Some(job)=living_horizon::distant_sight(&game.save.root,game.dim.id(),game.remote.is_some() && game.integrated.is_none(),eye,targets,start,1.) {
        state.herobrine_search=Some(HerobrineSearch{job,positions,eye,started:state.tick});
    }

}
fn start_herobrine(game:&Game<'_>,state:&mut State,viewer:[f64;3],position:[f64;3]) {
    let Some(kind)=game.res.player_type().clone() else{return;};
    let Some(animation)=living_horizon::herobrine::Herobrine::begin(position,viewer,false) else{return;};let f=animation.frame();let [x,y,z]=position;
    let mut mob=Mob::new_remote(u32::MAX,kind,horizon_core::geometry::Vec3::new(x,y,z),f.yaw);
    mob.skin=Some("entity/player/wide/steve".to_owned());mob.slim=false;mob.body_yaw=f.yaw;mob.previous_body_yaw=f.yaw;mob.head_yaw=f.yaw;mob.previous_head_yaw=f.yaw;
    let Some(c)=state.calendar.as_mut() else{return;};if let Err(error)=c.daily_came(4){eprintln!("Living Horizon: could not save calendar history: {error}");state.calendar=None;return;}state.herobrine=Some(HerobrineScene{animation,mob});
}
fn tick_waver(game:&Game<'_>,state:&mut State,viewer:horizon_core::geometry::Vec3) {
    if !living_horizon::easter_eggs_enabled() || state.world.1!="minecraft:overworld" {
        state.waver=None;if state.waver_search.as_ref().is_some_and(|s|s.job.as_ref().is_none_or(|j|j.is_finished())) {state.waver_search=None;}return;
    }
    let v=[viewer.x,viewer.y,viewer.z];let Some((eye,direction))=game.aim() else{return;};
    if let Some(waver)=state.waver.as_mut() {let p=waver.frame().position;let target=[p[0],p[1]+1.2,p[2]];
        let looked=living_horizon::ghost::looked_at(eye,direction,target) && ghost_sight(game,eye,target);
        let step=waver.tick(v,scene_drawn(game,v,p),looked);if !step.active {state.waver=None;}
        if step.newly_seen {let roll=ufo_random(state) as u32;if let Some(c)=state.calendar.as_mut() {if let Err(error)=c.daily_seen(5,roll){eprintln!("Living Horizon: could not save calendar history: {error}");state.calendar=None;state.waver=None;}}}return;
    }
    if state.waver_search.is_some() {
        let mut search=state.waver_search.take().unwrap();
        if let Some(job)=search.job.take() {if !job.is_finished(){search.job=Some(job);state.waver_search=Some(search);return;}
            let Ok(results)=job.join() else{return;};let count=(search.far.len()-search.cursor).min(96);
            for i in 0..count {search.visible[search.far[search.cursor+i]]=results.get(i)==Some(&Some(true));}search.cursor+=count;
        }
        if state.tick.saturating_sub(search.started)>400 || !state.calendar.as_ref().is_some_and(|c|c.calendar.daily_due(5)) || (0..3).map(|i|(eye[i]-search.eye[i]).powi(2)).sum::<f64>()>4. {return;}
        if search.cursor<search.far.len() {let end=(search.cursor+96).min(search.far.len());let targets=search.far[search.cursor..end].iter().map(|&i|{let p=search.points[i];[p[0],p[1]+1.6,p[2]]}).collect();let start=(f64::from(game.effective_render_distance().max(0))*16.-16.).max(2.);
            if let Some(job)=living_horizon::distant_sight(&game.save.root,game.dim.id(),game.remote.is_some() && game.integrated.is_none(),search.eye,targets,start,1.) {search.job=Some(job);}else{search.cursor=search.far.len();}
            state.waver_search=Some(search);return;
        }
        for (i,p) in search.points.iter().enumerate(){if search.visible[i] && (!scene_drawn(game,v,*p) || !ghost_sight(game,eye,[p[0],p[1]+1.6,p[2]])){search.visible[i]=false;}}
        let roll=ufo_random(state) as u32;let Some(p)=living_horizon::waver::choose_summit(&search.points,&search.visible,roll) else{return;};
        let Some(waver)=living_horizon::waver::Waver::begin(p,v,false) else{return;};let Some(c)=state.calendar.as_mut() else{return;};if let Err(error)=c.daily_came(5){eprintln!("Living Horizon: could not save calendar history: {error}");state.calendar=None;return;}state.waver=Some(waver);return;
    }
    if state.sea.is_some() || state.sea_search.is_some() || state.lost_pet.is_some() || state.pet_search.is_some() || state.herd.is_some() || state.herd_search.is_some(){return;}
    let roll=ufo_random(state) as u32;let Some(calendar)=state.calendar.as_ref() else{return;};if !state.waver_daily.due(&calendar.calendar,roll){return;}
    let reach=(f64::from(game.terrain_distance().max(0))*16.).min(400.);if reach<=60. {return;}
    let mut points=Vec::new();let mut visible=Vec::new();let mut far=Vec::new();
    for bearing in 0..32 {let angle=(bearing as f64+scene_unit(state))*std::f64::consts::TAU/32.;for ring in 0..10 {let distance=60.+(ring as f64+scene_unit(state))*(reach-60.)/10.;let x=(v[0]-angle.sin()*distance).floor()+0.5;let z=(v[2]+angle.cos()*distance).floor()+0.5;
        let Some(y)=ghost_ground(game,x as i32,z as i32,v[1]) else{continue;};let p=[x,y,z];if y<v[1]+12. || y<f64::from(game.dim.sea_level())+20. || !scene_drawn(game,v,p) || !ghost_sight(game,eye,[x,y+1.6,z]) {continue;}
        let loaded=game.world.is_loaded_at(x as i32,y.floor() as i32,z as i32);let i=points.len();points.push(p);visible.push(loaded);if !loaded {far.push(i);}
    }}
    if !points.is_empty(){state.waver_search=Some(WaverSearch{points,visible,far,cursor:0,job:None,eye,started:state.tick});}
}
fn tick_bigfoot(game:&Game<'_>,state:&mut State,viewer:horizon_core::geometry::Vec3) {
    if !living_horizon::easter_eggs_enabled() || state.world.1!="minecraft:overworld" {state.bigfoot=None;if state.forest_search.as_ref().is_some_and(|s|s.job.as_ref().is_none_or(|j|j.is_finished())) {state.forest_search=None;}return;}
    let v=[viewer.x,viewer.y,viewer.z];let Some((eye,_))=game.aim() else{return;};
    if let Some(figure)=state.bigfoot.as_mut() {let p=figure.frame().position;let drawn=scene_drawn(game,v,p);
        let alive=figure.tick(v,drawn,|x,z| {let xi=x.floor() as i32;let zi=z.floor() as i32;if game.world.is_loaded_at(xi,p[1].floor() as i32,zi){forest_ground(game,xi,zi,p[1]).map(|v|v.0)}else{None}},|at| {
            let x=at[0].floor() as i32;let z=at[2].floor() as i32;if game.world.is_loaded_at(x,at[1].floor() as i32,z){Some(ghost_sight(game,eye,[at[0],at[1]+2.3,at[2]]) || ghost_sight(game,eye,[at[0],at[1]+1.4,at[2]]))}else{None}
        });if !alive {state.bigfoot=None;}return;
    }
    if state.forest_search.is_some() {let mut search=state.forest_search.take().unwrap();
        if let Some(job)=search.job.take() {if !job.is_finished(){search.job=Some(job);state.forest_search=Some(search);return;}let Ok(results)=job.join() else{return;};let count=(search.far.len()-search.cursor).min(96);
            for i in 0..count {let (r,k)=search.far[search.cursor+i];search.routes[r].sight[k]=results.get(i)==Some(&Some(true));}search.cursor+=count;
        }
        if state.tick.saturating_sub(search.started)>400 || !state.calendar.as_ref().is_some_and(|c|c.calendar.allows(6)) || (0..3).map(|i|(eye[i]-search.eye[i]).powi(2)).sum::<f64>()>4. {return;}
        if search.cursor<search.far.len() {let end=(search.cursor+96).min(search.far.len());let length=f64::from(search.walk)*0.075;
            let targets=search.far[search.cursor..end].iter().map(|&(r,k)| {let route=&search.routes[r];[route.start[0]+route.direction[0]*length*k as f64/6.,route.heights[k]+2.3,route.start[2]+route.direction[1]*length*k as f64/6.]}).collect();
            let start=(f64::from(game.effective_render_distance().max(0))*16.-16.).max(2.);if let Some(job)=living_horizon::distant_sight(&game.save.root,game.dim.id(),game.remote.is_some() && game.integrated.is_none(),search.eye,targets,start,1.) {search.job=Some(job);}else{search.cursor=search.far.len();}state.forest_search=Some(search);return;
        }
        let distances:Vec<_>=search.routes.iter().map(|r|r.distance).collect();let sights:Vec<_>=search.routes.iter().map(|r|r.sight).collect();let roll=ufo_random(state) as u32;let Some(i)=living_horizon::bigfoot::choose_route(&distances,&sights,roll) else{return;};let route=&search.routes[i];
        if !scene_drawn(game,v,route.start){return;}let Some(figure)=living_horizon::bigfoot::Bigfoot::begin(route.start,route.direction,route.heights,route.sight,search.walk) else{return;};
        let roll=ufo_random(state) as u32;let Some(c)=state.calendar.as_mut() else{return;};if let Err(error)=c.shown(roll){eprintln!("Living Horizon: could not save calendar history: {error}");state.calendar=None;return;}state.bigfoot=Some(figure);return;
    }
    state.bigfoot_idle=state.bigfoot_idle.saturating_add(1);if state.bigfoot_idle<=6000 || state.lanterns.is_some() || state.lanterns_search.is_some() || state.glider.is_some() || state.glider_search.is_some() || state.watcher.is_some() || state.watcher_search.is_some() || state.statue.is_some() || state.statue_search.is_some() || state.sect.is_some() || state.sect_search.is_some() || (state.sea.is_some() || state.sea_search.is_some() || state.lost_pet.is_some() || state.pet_search.is_some() || state.herd.is_some() || state.herd_search.is_some() || state.ufo.is_some()) || state.ghost_villager.is_some() || state.ghost_villager_search.is_some() || state.pass.is_some() || state.ghost_boat.is_some() || state.ghost_boat_search.is_some() || !state.calendar.as_ref().is_some_and(|c|c.calendar.allows(6)) || ufo_random(state)%108000!=0 {return;}state.bigfoot_idle=0;
    let reach=(f64::from(game.terrain_distance().max(0))*16.).min(400.);if reach<=30. {return;}let walk=220+(ufo_random(state)%100) as u32;let length=f64::from(walk)*0.075;let mut routes=Vec::new();let mut far=Vec::new();
    for w in 0..64 {let angle=scene_unit(state)*std::f64::consts::TAU;let distant=w<48 && reach>80.;let (near,limit)=if distant {(80.,reach)}else{(30.,reach.min(80.))};if limit<=near {continue;}let distance=near+scene_unit(state)*(limit-near);let side=if ufo_random(state)&1==0 {1.}else{-1.};let direction=[angle.cos()*side,angle.sin()*side];let x=v[0]-angle.sin()*distance-direction[0]*8.;let z=v[2]+angle.cos()*distance-direction[1]*8.;
        let mut heights=[0.;7];let mut sight=[false;7];let mut unknown=Vec::new();let mut forest=0;let mut valid=true;
        for k in 0..7 {let xx=x+direction[0]*length*k as f64/6.;let zz=z+direction[1]*length*k as f64/6.;let Some((y,wooded))=forest_ground(game,xx.floor() as i32,zz.floor() as i32,if k==0 {v[1]}else{heights[k-1]}) else{valid=false;break;};if k>0 && (y-heights[k-1]).abs()>4. || !scene_drawn(game,v,[xx,y,zz]) {valid=false;break;}heights[k]=y;if wooded{forest+=1;}let clear=ghost_sight(game,eye,[xx,y+2.3,zz]);if game.world.is_loaded_at(xx.floor() as i32,y.floor() as i32,zz.floor() as i32){sight[k]=clear;}else if clear{unknown.push(k);}}
        if !valid || forest<4 {continue;}let i=routes.len();routes.push(ForestRoute{start:[x,heights[0],z],direction,heights,sight,distance});for k in unknown {far.push((i,k));}
    }
    if !routes.is_empty(){state.forest_search=Some(ForestSearch{routes,far,cursor:0,job:None,eye,started:state.tick,walk});}
}
/// A loaded or remembered exposed water column, with unknown left unavailable.
fn scene_water(game:&Game<'_>,x:i32,z:i32,hint:f64)->Option<f64> {
    if game.world.is_loaded_at(x,hint.floor() as i32,z) {let top=game.rain_height(x,z);let y=top.checked_sub(1)?;if !game.world.is_loaded_at(x,y,z){return None;}return (game.res.facts().get(game.world.block(x,y,z)).fluid==horizon_items::blocks::Fluid::Water).then_some(f64::from(top));}
    let (state,top)=living_horizon::distant_water(&game.save.root,game.dim.id(),game.remote.is_some() && game.integrated.is_none(),x,z)?;
    (game.res.facts().get(horizon_world::registry::BlockStateId(state)).fluid==horizon_items::blocks::Fluid::Water).then_some(f64::from(top))
}
fn tick_ghost_boat(game:&Game<'_>,state:&mut State,viewer:horizon_core::geometry::Vec3) {
    if !living_horizon::easter_eggs_enabled() || state.world.1!="minecraft:overworld" {state.ghost_boat=None;if state.ghost_boat_search.as_ref().is_some_and(|s|s.job.as_ref().is_none_or(|j|j.is_finished())){state.ghost_boat_search=None;}return;}
    let v=[viewer.x,viewer.y,viewer.z];let Some((eye,direction))=game.aim() else{return;};
    if let Some(boat)=state.ghost_boat.as_mut() {let p=boat.frame().position;let target=[p[0],p[1]+1.,p[2]];let looked=living_horizon::ghost::looked_at(eye,direction,target) && ghost_sight(game,eye,target);
        let alive=boat.tick(v,scene_drawn(game,v,p),!game.dark_outside(),looked,|x,z| {let xi=x.floor() as i32;let zi=z.floor() as i32;if game.world.is_loaded_at(xi,p[1].floor() as i32,zi){scene_water(game,xi,zi,p[1]).is_some()}else{true}});if !alive {state.ghost_boat=None;}return;
    }
    if state.ghost_boat_search.is_some() {let mut search=state.ghost_boat_search.take().unwrap();
        if let Some(job)=search.job.take() {if !job.is_finished(){search.job=Some(job);state.ghost_boat_search=Some(search);return;}let Ok(results)=job.join() else{return;};let count=(search.far.len()-search.cursor).min(96);for i in 0..count{search.visible[search.far[search.cursor+i]]=results.get(i)==Some(&Some(true));}search.cursor+=count;}
        if state.tick.saturating_sub(search.started)>400 || !game.dark_outside() || !state.calendar.as_ref().is_some_and(|c|c.calendar.allows(7)) || (0..3).map(|i|(eye[i]-search.eye[i]).powi(2)).sum::<f64>()>4. {return;}
        if search.cursor<search.far.len() {let end=(search.cursor+96).min(search.far.len());let targets=search.far[search.cursor..end].iter().map(|&i|{let p=search.points[i];[p[0],p[1]+0.8,p[2]]}).collect();let start=(f64::from(game.effective_render_distance().max(0))*16.-16.).max(2.);
            if let Some(job)=living_horizon::distant_sight(&game.save.root,game.dim.id(),game.remote.is_some() && game.integrated.is_none(),search.eye,targets,start,1.){search.job=Some(job);}else{search.cursor=search.far.len();}state.ghost_boat_search=Some(search);return;
        }
        let choices:Vec<_>=search.points.iter().zip(&search.visible).filter_map(|(p,seen)|(*seen && scene_drawn(game,v,*p) && ghost_sight(game,eye,[p[0],p[1]+0.8,p[2]])).then_some(*p)).collect();if choices.is_empty(){return;}let index=(ufo_random(state) as usize)%choices.len();let p=choices[index];
        let angle=scene_unit(state)*std::f64::consts::TAU;let direction=[angle.sin(),angle.cos()];let yaw=(scene_unit(state)*360.) as f32;let turn=(0.05+scene_unit(state)*0.1) as f32*if ufo_random(state)&1==0 {1.}else{-1.};
        let Some(boat)=living_horizon::ghost_boat::GhostBoat::begin(p,direction,yaw,turn,false) else{return;};let roll=ufo_random(state) as u32;let Some(c)=state.calendar.as_mut() else{return;};if let Err(error)=c.shown(roll){eprintln!("Living Horizon: could not save calendar history: {error}");state.calendar=None;return;}state.ghost_boat=Some(boat);return;
    }
    state.ghost_boat_idle=state.ghost_boat_idle.saturating_add(1);if state.ghost_boat_idle<=6000 || state.lanterns.is_some() || state.lanterns_search.is_some() || state.glider.is_some() || state.glider_search.is_some() || state.watcher.is_some() || state.watcher_search.is_some() || state.statue.is_some() || state.statue_search.is_some() || state.sect.is_some() || state.sect_search.is_some() || !game.dark_outside() || state.ghost_villager.is_some() || state.ghost_villager_search.is_some() || (state.sea.is_some() || state.sea_search.is_some() || state.lost_pet.is_some() || state.pet_search.is_some() || state.herd.is_some() || state.herd_search.is_some() || state.ufo.is_some()) || state.pass.is_some() || state.bigfoot.is_some() || state.forest_search.is_some() || !state.calendar.as_ref().is_some_and(|c|c.calendar.allows(7)) || ufo_random(state)%96000!=0{return;}state.ghost_boat_idle=0;
    let reach=(f64::from(game.terrain_distance().max(0))*16.).min(400.);if reach<=50. {return;}let mut points=Vec::new();let mut visible=Vec::new();let mut far=Vec::new();
    for _ in 0..84 {let angle=scene_unit(state)*std::f64::consts::TAU;let distance=50.+scene_unit(state)*(reach-50.);let x=(v[0]-angle.sin()*distance).floor() as i32;let z=(v[2]+angle.cos()*distance).floor() as i32;let mut center=None;let mut open=true;
        for (dx,dz) in [(0,0),(4,0),(-4,0),(0,4),(0,-4)] {let Some(y)=scene_water(game,x+dx,z+dz,v[1]) else{open=false;break;};if !scene_drawn(game,v,[f64::from(x+dx),y,f64::from(z+dz)]) {open=false;break;}if dx==0 && dz==0{center=Some(y);}}
        let Some(y)=center.filter(|_|open) else{continue;};let p=[f64::from(x)+0.5,y,f64::from(z)+0.5];if !ghost_sight(game,eye,[p[0],p[1]+0.8,p[2]]) {continue;}
        let loaded=game.world.is_loaded_at(x,y.floor() as i32,z);let i=points.len();points.push(p);visible.push(loaded);if !loaded {far.push(i);}
    }
    if !points.is_empty(){state.ghost_boat_search=Some(GhostBoatSearch{points,visible,far,cursor:0,job:None,eye,started:state.tick});}
}
/// A dry natural street, field or path, never a roof or leaf canopy.
fn street_ground(game:&Game<'_>,x:i32,z:i32,hint:f64)->Option<f64> {
    let (state,y)=if game.world.is_loaded_at(x,hint.floor() as i32,z){let y=ghost_ground(game,x,z,hint)?;let by=(y-0.001).floor() as i32;(game.world.block(x,by,z).0,y)}else{let (state,top,_)=living_horizon::distant_surface(&game.save.root,game.dim.id(),game.remote.is_some() && game.integrated.is_none(),x,z)?;(state,f64::from(top))};
    let facts=game.res.facts().get(horizon_world::registry::BlockStateId(state));let name=facts.name.as_ref();
    if facts.fluid!=horizon_items::blocks::Fluid::None{return None;}
    let natural=["minecraft:dirt","minecraft:sand","minecraft:snow"].iter().any(|tag|game.res.items().block_in_tag(tag,name)) || ["minecraft:dirt_path","minecraft:gravel","minecraft:farmland"].contains(&name);
    natural.then_some(y)
}
fn village_centers(game:&Game<'_>,state:&State,viewer:[f64;3],reach:f64)->Vec<[f64;3]> {
    let mut found=Vec::new();for &(x,y,z) in game.world.block_entities.keys() {let facts=game.res.facts().get(game.world.block(x,y,z));if facts.name.as_ref()=="minecraft:bell" {found.push([f64::from(x)+0.5,f64::from(y),f64::from(z)+0.5]);}}
    for m in &game.mobs {if &*m.kind.id=="minecraft:villager" && m.health>0. {found.push([m.position.x,m.position.y,m.position.z]);}}
    for (_,p) in state.memories.iter().chain(state.shared.iter()) {let m=&p.mob;if &*m.kind.id=="minecraft:villager" {found.push([m.position.x,m.position.y,m.position.z]);}}
    found.retain(|p|(p[0]-viewer[0]).hypot(p[2]-viewer[2])<=reach+32.);found.sort_by(|a,b|{let dist=|p:&[f64;3]|(0..3).map(|i|(p[i]-viewer[i]).powi(2)).sum::<f64>();dist(a).total_cmp(&dist(b))});found.truncate(24);found
}
fn tick_ghost_villager(game:&Game<'_>,state:&mut State,viewer:horizon_core::geometry::Vec3) {
    if !living_horizon::easter_eggs_enabled() || state.world.1!="minecraft:overworld" {state.ghost_villager=None;if state.ghost_villager_search.as_ref().is_some_and(|s|s.job.as_ref().is_none_or(|j|j.is_finished())){state.ghost_villager_search=None;}return;}
    let v=[viewer.x,viewer.y,viewer.z];let Some((eye,direction))=game.aim() else{return;};
    if state.ghost_villager.is_some() {let random=ufo_random(state);let look=(scene_unit(state)*120.-60.) as f32;let ghost=state.ghost_villager.as_mut().unwrap();if random%60==0 {ghost.glance(look);}let p=ghost.frame().position;let target=[p[0],p[1]+1.6,p[2]];let looked=living_horizon::ghost::looked_at(eye,direction,target) && ghost_sight(game,eye,target);
        let step=ghost.tick(v,scene_drawn(game,v,p),!game.dark_outside(),looked,|x,z,sampled| {let xi=x.floor() as i32;let zi=z.floor() as i32;if game.world.is_loaded_at(xi,sampled.floor() as i32,zi){street_ground(game,xi,zi,sampled)}else{Some(sampled)}});
        if !step.active {state.ghost_villager=None;return;}if step.needs_route {let p=ghost.frame().position;let home=ghost.home();let floor=ghost.floor();let mut angle=scene_unit(state)*std::f64::consts::TAU;let hop=3.+scene_unit(state)*7.;let mut dir=[-angle.sin(),angle.cos()];if (p[0]+dir[0]*hop-home[0]).hypot(p[2]+dir[1]*hop-home[1])>24. {angle=(-(home[0]-p[0])).atan2(home[1]-p[2]);dir=[-angle.sin(),angle.cos()];}
            let mut heights=[floor;5];let mut good=true;for k in 1..5 {let x=(p[0]+dir[0]*hop*k as f64/4.).floor() as i32;let z=(p[2]+dir[1]*hop*k as f64/4.).floor() as i32;let Some(y)=street_ground(game,x,z,heights[k-1]) else{good=false;break;};if (y-heights[k-1]).abs()>1. {good=false;break;}heights[k]=y;}
            let pause=20+(ufo_random(state)%100) as u32;if let Some(ghost)=state.ghost_villager.as_mut(){ghost.set_route(if good {dir}else{[0.,0.]},hop,heights,pause);}
        }return;
    }
    if state.ghost_villager_search.is_some(){let mut search=state.ghost_villager_search.take().unwrap();
        if let Some(job)=search.job.take(){if !job.is_finished(){search.job=Some(job);state.ghost_villager_search=Some(search);return;}let Ok(results)=job.join() else{return;};let count=(search.far.len()-search.cursor).min(96);for i in 0..count{search.visible[search.far[search.cursor+i]]=results.get(i)==Some(&Some(true));}search.cursor+=count;}
        if state.tick.saturating_sub(search.started)>400 || !game.dark_outside() || !state.calendar.as_ref().is_some_and(|c|c.calendar.allows(8)) || (0..3).map(|i|(eye[i]-search.eye[i]).powi(2)).sum::<f64>()>4. {return;}
        if search.cursor<search.far.len(){let end=(search.cursor+96).min(search.far.len());let targets=search.far[search.cursor..end].iter().map(|&i|{let p=search.points[i];[p[0],p[1]+1.8,p[2]]}).collect();let start=(f64::from(game.effective_render_distance().max(0))*16.-16.).max(2.);if let Some(job)=living_horizon::distant_sight(&game.save.root,game.dim.id(),game.remote.is_some() && game.integrated.is_none(),search.eye,targets,start,1.){search.job=Some(job);}else{search.cursor=search.far.len();}state.ghost_villager_search=Some(search);return;}
        let choices:Vec<_>=search.points.iter().zip(&search.visible).filter_map(|(p,seen)|(*seen && scene_drawn(game,v,*p) && ghost_sight(game,eye,[p[0],p[1]+1.8,p[2]])).then_some(*p)).collect();if choices.is_empty(){return;}let p=choices[(ufo_random(state) as usize)%choices.len()];let yaw=(scene_unit(state)*360.) as f32;let pause=40+(ufo_random(state)%100) as u32;let phase=scene_unit(state)*std::f64::consts::TAU;
        let Some(ghost)=living_horizon::ghost_villager::GhostVillager::begin(p,yaw,pause,phase,false) else{return;};let roll=ufo_random(state) as u32;let Some(c)=state.calendar.as_mut() else{return;};if let Err(error)=c.shown(roll){eprintln!("Living Horizon: could not save calendar history: {error}");state.calendar=None;return;}state.ghost_villager=Some(ghost);return;
    }
    state.ghost_villager_idle=state.ghost_villager_idle.saturating_add(1);if state.ghost_villager_idle<=6000 || state.lanterns.is_some() || state.lanterns_search.is_some() || state.glider.is_some() || state.glider_search.is_some() || state.watcher.is_some() || state.watcher_search.is_some() || state.statue.is_some() || state.statue_search.is_some() || state.sect.is_some() || state.sect_search.is_some() || !game.dark_outside() || (state.sea.is_some() || state.sea_search.is_some() || state.lost_pet.is_some() || state.pet_search.is_some() || state.herd.is_some() || state.herd_search.is_some() || state.ufo.is_some()) || state.pass.is_some() || state.bigfoot.is_some() || state.forest_search.is_some() || state.ghost_boat.is_some() || state.ghost_boat_search.is_some() || !state.calendar.as_ref().is_some_and(|c|c.calendar.allows(8)) || ufo_random(state)%48000!=0{return;}state.ghost_villager_idle=0;
    let reach=(f64::from(game.terrain_distance().max(0))*16.).min(400.);if reach<=40. {return;}let villages=village_centers(game,state,v,reach);if villages.is_empty(){return;}let mut points=Vec::new();let mut visible=Vec::new();let mut far=Vec::new();
    for _ in 0..64 {let center=villages[(ufo_random(state) as usize)%villages.len()];let angle=scene_unit(state)*std::f64::consts::TAU;let offset=scene_unit(state).sqrt()*32.;let x=(center[0]+angle.cos()*offset).floor() as i32;let z=(center[2]+angle.sin()*offset).floor() as i32;let Some(y)=street_ground(game,x,z,center[1]) else{continue;};let p=[f64::from(x)+0.5,y,f64::from(z)+0.5];let dist=(p[0]-v[0]).hypot(p[2]-v[2]);if dist<40. || dist>reach || !scene_drawn(game,v,p) || !ghost_sight(game,eye,[p[0],p[1]+1.8,p[2]]){continue;}
        let loaded=game.world.is_loaded_at(x,y.floor() as i32,z);let i=points.len();points.push(p);visible.push(loaded);if !loaded {far.push(i);}
    }if !points.is_empty(){state.ghost_villager_search=Some(GhostVillagerSearch{points,visible,far,cursor:0,job:None,eye,started:state.tick});}
}
// A local world's owner is the integrated server, not the client's temporary SaveDir.
/// A possible campfire and the sampled route towards the viewer.
struct SectSite {fire:[f64;3],heights:[f64;7]}
fn sect_column(game:&Game<'_>,x:i32,z:i32,hint:f64,center:bool)->Option<living_horizon::sect::Column> {
    let y=ghost_ground(game,x,z,hint)?;let loaded=game.world.is_loaded_at(x,y.floor() as i32,z);
    let block=if loaded {game.world.block(x,(y-0.001).floor() as i32,z).0}else{living_horizon::distant_surface(&game.save.root,game.dim.id(),game.remote.is_some() && game.integrated.is_none(),x,z)?.0};
    let facts=game.res.facts().get(horizon_world::registry::BlockStateId(block));let name=facts.name.as_ref();
    let open=facts.fluid==horizon_items::blocks::Fluid::None && !game.res.items().block_in_tag("minecraft:leaves",name) && !game.res.items().block_in_tag("minecraft:ice",name) && (!center || !loaded || f64::from(game.rain_height(x,z))<=y+0.001);
    Some(living_horizon::sect::Column{height:y,open})
}
/// Collect up to 48 open, flat sites; visibility is checked separately in a bounded batch.
fn sect_sites(game:&Game<'_>,state:&mut State,viewer:[f64;3])->Vec<SectSite> {
    let far=(f64::from(game.terrain_distance().max(0))*16.).min(300.);if far<=80. {return Vec::new();}let mut sites=Vec::new();
    for _ in 0..48 {let angle=scene_unit(state)*std::f64::consts::TAU;let distance=80.+scene_unit(state)*(far-80.);let x=(viewer[0]-angle.sin()*distance).floor()+0.5;let z=(viewer[2]+angle.cos()*distance).floor()+0.5;
        let center=sect_column(game,x.floor() as i32,z.floor() as i32,viewer[1],true);let mut ring=[None;4];for (i,part) in ring.iter_mut().enumerate(){let a=i as f64*std::f64::consts::FRAC_PI_2;*part=sect_column(game,(x+a.cos()*3.1).floor() as i32,(z+a.sin()*3.1).floor() as i32,viewer[1],false);}
        let mut along=[None;5];for (i,height) in along.iter_mut().enumerate(){let t=(i+1) as f64/6.;*height=ghost_ground(game,(x+(viewer[0]-x)*t).floor() as i32,(z+(viewer[2]-z)*t).floor() as i32,viewer[1]);}
        if let Some(heights)=living_horizon::sect::site(center,ring,along,viewer[1]) {let fire=[x,heights[0],z];if scene_drawn(game,viewer,fire){sites.push(SectSite{fire,heights});}}
    }sites
}
fn tick_sect(game:&mut Game<'_>,state:&mut State,viewer:horizon_core::geometry::Vec3) {
    if !living_horizon::easter_eggs_enabled() || state.world.1!="minecraft:overworld" {state.sect=None;if state.sect_search.as_ref().is_some_and(|s|s.job.as_ref().is_none_or(|j|j.is_finished())){state.sect_search=None;}return;}
    let v=[viewer.x,viewer.y,viewer.z];let Some((eye,direction))=game.aim() else{return;};
    if let Some(look)=state.sect_look.take(){if !look.job.is_finished(){state.sect_look=Some(look);}else if let Ok(results)=look.job.join(){if let Some(scene)=state.sect.as_mut(){for (k,(i,p)) in look.people.iter().enumerate(){if scene.people.get(*i).is_some_and(|person|living_horizon::sect::sight_current(look.generation,state.sect_generation,look.started,state.tick,look.eye,eye,*p,person.position)) {let seen=living_horizon::sect::combined_sight(results.get(k*2).copied().flatten(),results.get(k*2+1).copied().flatten());scene.apply_sight(*i,seen);}}}}}
    let smoke_roll=if state.sect.is_some(){ufo_random(state)}else{0};
    if let Some(scene)=state.sect.as_mut() {let fire=scene.fire;let delta=[fire[0]-eye[0],fire[1]+1.2-eye[1],fire[2]-eye[2]];let dist=(delta.iter().map(|n|n*n).sum::<f64>()).sqrt();let cone=(2.5f64.to_radians()).max((4./dist.max(0.001)).atan());let aimed=dist>0. && direction.iter().zip(delta).map(|(a,b)|a*b/dist).sum::<f64>()>cone.cos() && ghost_sight(game,eye,[fire[0],fire[1]+1.2,fire[2]]);
        let active=scene.tick(v,!game.dark_outside(),game.scoping(),aimed,scene_drawn(game,v,fire),|p|scene_drawn(game,v,p),|x,z|ghost_ground(game,x.floor() as i32,z.floor() as i32,fire[1]),|_,p|{if game.world.is_loaded_at(p[0].floor() as i32,p[1].floor() as i32,p[2].floor() as i32){Some(ghost_sight(game,eye,[p[0],p[1]+1.6,p[2]]) || ghost_sight(game,eye,[p[0],p[1]+1.,p[2]]))}else{None}});
        if active && scene.scattering && scene.age%4==0 && state.sect_look.is_none(){let people:Vec<_>=scene.people.iter().enumerate().filter(|(_,p)|!p.gone && p.walked>=132 && !game.world.is_loaded_at(p.position[0].floor() as i32,p.position[1].floor() as i32,p.position[2].floor() as i32)).map(|(i,p)|(i,p.position)).collect();if !people.is_empty(){let targets=people.iter().flat_map(|(_,p)|[[p[0],p[1]+1.6,p[2]],[p[0],p[1]+1.,p[2]]]).collect();let start=(f64::from(game.effective_render_distance().max(0))*16.-16.).max(2.);if let Some(job)=living_horizon::distant_sight(&game.save.root,game.dim.id(),game.remote.is_some() && game.integrated.is_none(),eye,targets,start,1.){state.sect_look=Some(SectLook{job,people,eye,started:state.tick,generation:state.sect_generation});}}}
        if active && scene.fire_on && smoke_roll%100<11 {let pos=[fire[0].floor() as i32,fire[1].floor() as i32,fire[2].floor() as i32];for _ in 0..(2+(smoke_roll>>8)%2) {horizon_client::animate_tick::make_campfire_smoke(&mut game.particles,pos,false,false);}}
        if !active {state.sect=None;}return;
    }
    if let Some(mut search)=state.sect_search.take() {if let Some(job)=search.job.take(){if !job.is_finished(){search.job=Some(job);state.sect_search=Some(search);return;}let Ok(results)=job.join() else{return;};for (i,&index) in search.far.iter().enumerate(){search.visible[index]=results.get(i)==Some(&Some(true));}}
        if state.tick.saturating_sub(search.started)>400 || !game.dark_outside() || !state.calendar.as_ref().is_some_and(|c|c.calendar.allows(9)) || (0..3).map(|i|(eye[i]-search.eye[i]).powi(2)).sum::<f64>()>4. {return;}
        let choices:Vec<_>=search.sites.iter().zip(&search.visible).filter_map(|(site,seen)|(*seen && scene_drawn(game,v,site.fire) && ghost_sight(game,eye,[site.fire[0],site.fire[1]+1.6,site.fire[2]])).then_some(site)).collect();if choices.is_empty(){return;}let selected=(ufo_random(state) as usize)%choices.len();let site=choices[selected];let fire=site.fire;let heights=site.heights;
        let count=6+(ufo_random(state)%3) as usize;let start=scene_unit(state)*std::f64::consts::TAU;let mut members=Vec::with_capacity(count);for i in 0..count{let angle=start+i as f64*std::f64::consts::TAU/count as f64+(scene_unit(state)-0.5)*0.25;let x=fire[0]+angle.cos()*2.6;let z=fire[2]+angle.sin()*2.6;let ground=ghost_ground(game,x.floor() as i32,z.floor() as i32,fire[1]).unwrap_or(fire[1]);members.push(living_horizon::sect::Member{angle,ground,offset:(scene_unit(state)*40.-20.) as f32,turn_at:if i==0{0}else{10+(ufo_random(state)%30) as u32},stand_at:if i==0{0}else{4+(ufo_random(state)%30) as u32}});}
        let running=ufo_random(state)%2==0;let Some(scene)=living_horizon::sect::Sect::begin(fire,[v[0],v[2]],heights,&members,running,false) else{return;};let roll=ufo_random(state) as u32;let Some(calendar)=state.calendar.as_mut() else{return;};if let Err(error)=calendar.shown(roll){eprintln!("Living Horizon: could not save calendar history: {error}");state.calendar=None;return;}state.sect_generation=state.sect_generation.wrapping_add(1);state.sect=Some(scene);return;
    }
    state.sect_idle=state.sect_idle.saturating_add(1);if state.sect_idle<=6000 || state.lanterns.is_some() || state.lanterns_search.is_some() || state.glider.is_some() || state.glider_search.is_some() || state.watcher.is_some() || state.watcher_search.is_some() || state.statue.is_some() || state.statue_search.is_some() || !game.dark_outside() || (state.sea.is_some() || state.sea_search.is_some() || state.lost_pet.is_some() || state.pet_search.is_some() || state.herd.is_some() || state.herd_search.is_some() || state.ufo.is_some()) || state.pass.is_some() || state.bigfoot.is_some() || state.forest_search.is_some() || state.ghost_boat.is_some() || state.ghost_boat_search.is_some() || state.ghost_villager.is_some() || state.ghost_villager_search.is_some() || !state.calendar.as_ref().is_some_and(|c|c.calendar.allows(9)) || ufo_random(state)%72000!=0{return;}state.sect_idle=0;
    let sites=sect_sites(game,state,v);if sites.is_empty(){return;}let mut visible=vec![false;sites.len()];let mut far=Vec::new();for (i,site) in sites.iter().enumerate(){let p=site.fire;if !ghost_sight(game,eye,[p[0],p[1]+1.6,p[2]]){continue;}if game.world.is_loaded_at(p[0].floor() as i32,p[1].floor() as i32,p[2].floor() as i32){visible[i]=true;}else{far.push(i);}}
    let job=if far.is_empty(){None}else{let targets=far.iter().map(|&i|{let p=sites[i].fire;[p[0],p[1]+1.6,p[2]]}).collect();let start=(f64::from(game.effective_render_distance().max(0))*16.-16.).max(2.);living_horizon::distant_sight(&game.save.root,game.dim.id(),game.remote.is_some() && game.integrated.is_none(),eye,targets,start,1.)};state.sect_search=Some(SectSearch{sites,visible,far,job,eye,started:state.tick});
}
fn statue_on_screen(game:&Game<'_>,eye:[f64;3],direction:[f64;3],position:[f64;3])->bool {
    let [w,h]=game.renderer.as_ref().map_or([16,9],|r|[r.config.width,r.config.height]);let aspect=f64::from(w)/f64::from(h.max(1));living_horizon::statue::on_screen(eye,direction,f64::from(game.yaw),[position[0],position[1]+1.7,position[2]],f64::from(game.settings.fov),aspect)
}
fn statue_search(game:&Game<'_>,state:&mut State,viewer:[f64;3],eye:[f64;3],direction:[f64;3],moving:bool,origin:[f64;3]) {
    let far=(f64::from(game.terrain_distance().max(0))*16.).min(250.);if !moving && far<=60. {return;}let count=if moving {6}else{48};let mut points=Vec::new();let mut visible=Vec::new();let mut distant=Vec::new();
    let dx=viewer[0]-origin[0];let dz=viewer[2]-origin[2];let distance=dx.hypot(dz);if moving && distance<=18. {return;}
    for _ in 0..count {let (x,z)=if moving {let step=(6.+scene_unit(state)*6.).min(distance-18.);let aside=(scene_unit(state)+scene_unit(state)+scene_unit(state)+scene_unit(state)-2.)*3.46;((origin[0]+dx/distance*step-dz/distance*aside).floor()+0.5,(origin[2]+dz/distance*step+dx/distance*aside).floor()+0.5)}else{let a=scene_unit(state)*std::f64::consts::TAU;let d=60.+scene_unit(state)*(far-60.);((viewer[0]-a.sin()*d).floor()+0.5,(viewer[2]+a.cos()*d).floor()+0.5)};
        let Some(y)=ghost_ground(game,x.floor() as i32,z.floor() as i32,origin[1]) else{continue;};let p=[x,y,z];if (moving && (y-origin[1]).abs()>8.) || (!moving && statue_on_screen(game,eye,direction,p)) || !scene_drawn(game,viewer,p) || !ghost_sight(game,eye,[x,y+1.7,z]){continue;}
        let i=points.len();points.push(p);let loaded=game.world.is_loaded_at(x.floor() as i32,y.floor() as i32,z.floor() as i32);visible.push(loaded);if !loaded{distant.push(i);}
    }
    let job=if distant.is_empty(){None}else{let targets=distant.iter().map(|&i|{let p=points[i];[p[0],p[1]+1.7,p[2]]}).collect();let start=(f64::from(game.effective_render_distance().max(0))*16.-16.).max(2.);living_horizon::distant_sight(&game.save.root,game.dim.id(),game.remote.is_some() && game.integrated.is_none(),eye,targets,start,1.)};state.statue_search=Some(StatueSearch{points,visible,far:distant,job,eye,started:state.tick,generation:state.statue_generation,moving});
}
fn tick_statue(game:&Game<'_>,state:&mut State,viewer:horizon_core::geometry::Vec3) {
    if !living_horizon::easter_eggs_enabled() || state.world.1!="minecraft:overworld" {state.statue=None;if state.statue_search.as_ref().is_some_and(|s|s.job.as_ref().is_none_or(|j|j.is_finished())){state.statue_search=None;}return;}
    let v=[viewer.x,viewer.y,viewer.z];let Some((eye,direction))=game.aim() else{return;};
    if let Some(mut search)=state.statue_search.take(){let ready=match search.job.take(){Some(job) if !job.is_finished()=>{search.job=Some(job);false},Some(job)=>{if let Ok(results)=job.join(){for (i,&index) in search.far.iter().enumerate(){search.visible[index]=results.get(i)==Some(&Some(true));}}true},None=>true};
        if !ready {state.statue_search=Some(search);}else if search.generation==state.statue_generation && state.tick.saturating_sub(search.started)<=400 && (0..3).map(|i|(eye[i]-search.eye[i]).powi(2)).sum::<f64>()<=4. {let points:Vec<_>=search.points.iter().zip(&search.visible).filter_map(|(p,seen)|(*seen && scene_drawn(game,v,*p) && ghost_sight(game,eye,[p[0],p[1]+1.7,p[2]]) && (search.moving || !statue_on_screen(game,eye,direction,*p))).then_some(*p)).collect();
            if search.moving {if let Some(statue)=state.statue.as_mut(){statue.planned(points.first().copied());}}else if !points.is_empty() && state.calendar.as_ref().is_some_and(|c|c.calendar.allows(10)){let mut choice=points[(ufo_random(state) as usize)%points.len()];for _ in 0..2{let p=points[(ufo_random(state) as usize)%points.len()];if p[1]>choice[1]{choice=p;}}if let Some(statue)=living_horizon::statue::Statue::begin(choice,v){let roll=ufo_random(state) as u32;if let Some(calendar)=state.calendar.as_mut(){if calendar.shown(roll).is_ok(){state.statue_generation=state.statue_generation.wrapping_add(1);state.statue_look=STATUE_NEXT_LOOK.with(|next|{let look=next.get();next.set((look+1)%3);look});state.statue=Some(statue);}else{state.calendar=None;}}}}
        }else if search.moving {if let Some(statue)=state.statue.as_mut(){statue.planned(None);}}
    }
    let roll=ufo_random(state) as u32;let side=ufo_random(state)%2==0;
    if let Some(statue)=state.statue.as_mut(){let p=statue.frame().position;let shown=statue_on_screen(game,eye,direction,p);let next_on=statue.next().is_some_and(|p|statue_on_screen(game,eye,direction,p));let visible=ghost_sight(game,eye,[p[0],p[1]+1.7,p[2]]);let step=statue.tick(v,scene_drawn(game,v,p),shown,visible,next_on,roll,side);if !step.active{state.statue=None;}else if step.plan{state.statue_generation=state.statue_generation.wrapping_add(1);statue_search(game,state,v,eye,direction,true,p);}return;}
    if state.statue_search.is_some(){return;}state.statue_idle=state.statue_idle.saturating_add(1);if state.statue_idle<=6000 || state.lanterns.is_some() || state.lanterns_search.is_some() || state.glider.is_some() || state.glider_search.is_some() || state.watcher.is_some() || state.watcher_search.is_some() || (state.sea.is_some() || state.sea_search.is_some() || state.lost_pet.is_some() || state.pet_search.is_some() || state.herd.is_some() || state.herd_search.is_some() || state.ufo.is_some()) || state.pass.is_some() || state.bigfoot.is_some() || state.forest_search.is_some() || state.ghost_boat.is_some() || state.ghost_boat_search.is_some() || state.ghost_villager.is_some() || state.ghost_villager_search.is_some() || state.sect.is_some() || state.sect_search.is_some() || !state.calendar.as_ref().is_some_and(|c|c.calendar.allows(10)) || ufo_random(state)%108000!=0{return;}state.statue_idle=0;statue_search(game,state,v,eye,direction,false,v);
}
fn watcher_in_scope(game:&Game<'_>,eye:[f64;3],direction:[f64;3],position:[f64;3],fraction:f64)->bool {
    let [w,h]=game.renderer.as_ref().map_or([16,9],|r|[r.config.width,r.config.height]);let aspect=f64::from(w)/f64::from(h.max(1));living_horizon::watcher::in_scope(eye,direction,f64::from(game.yaw),[position[0],position[1]+1.62,position[2]],f64::from(game.settings.fov),aspect,fraction)
}
fn tick_watcher(game:&Game<'_>,state:&mut State,viewer:horizon_core::geometry::Vec3) {
    if !living_horizon::easter_eggs_enabled() || state.world.1!="minecraft:overworld" {state.watcher=None;state.watcher_session=Default::default();if state.watcher_search.as_ref().is_some_and(|s|s.job.as_ref().is_none_or(|j|j.is_finished())){state.watcher_search=None;}return;}
    let v=[viewer.x,viewer.y,viewer.z];let Some((eye,direction))=game.aim() else{return;};let scoping=game.scoping();
    let roll=ufo_random(state) as u32;if let Some(watcher)=state.watcher.as_mut(){let p=watcher.frame().position;let viewed=watcher_in_scope(game,eye,direction,p,1.);let sight=ghost_sight(game,eye,[p[0],p[1]+1.62,p[2]]);if !watcher.tick(v,eye,scene_drawn(game,v,p),scoping,viewed,sight,roll){state.watcher=None;}return;}
    if let Some(mut search)=state.watcher_search.take(){if let Some(job)=search.job.take(){if !job.is_finished(){search.job=Some(job);state.watcher_search=Some(search);return;}let Ok(results)=job.join() else{return;};for (i,&index) in search.far.iter().enumerate(){search.visible[index]=results.get(i)==Some(&Some(true));}}
        if !scoping || state.tick.saturating_sub(search.started)>400 || !state.calendar.as_ref().is_some_and(|c|c.calendar.allows(11)) || (0..3).map(|i|(eye[i]-search.eye[i]).powi(2)).sum::<f64>()>4. {return;}
        let mut best=None;for (p,seen) in search.points.iter().zip(&search.visible){if !*seen || !scene_drawn(game,v,*p) || !watcher_in_scope(game,eye,direction,*p,0.6) || !ghost_sight(game,eye,[p[0],p[1]+1.5,p[2]]){continue;}if best.is_none_or(|old:[f64;3]|p[1]>old[1]){best=Some(*p);}}
        let Some(p)=best else{return;};let roll=ufo_random(state) as u32;let Some(watcher)=living_horizon::watcher::Watcher::begin(p,eye,false,roll) else{return;};let skin=(ufo_random(state)%17) as u8;let skin=if skin>=15 {skin+1}else{skin};let roll=ufo_random(state) as u32;let Some(calendar)=state.calendar.as_mut() else{return;};if let Err(error)=calendar.shown(roll){eprintln!("Living Horizon: could not save calendar history: {error}");state.calendar=None;return;}state.watcher_skin=skin;state.watcher=Some(watcher);return;
    }
    let quiet=state.sea.is_none() && state.sea_search.is_none() && state.lost_pet.is_none() && state.pet_search.is_none() && state.herd.is_none() && state.herd_search.is_none() && state.lanterns.is_none() && state.lanterns_search.is_none() && state.glider.is_none() && state.glider_search.is_none() && state.ufo.is_none() && state.pass.is_none() && state.bigfoot.is_none() && state.forest_search.is_none() && state.ghost_boat.is_none() && state.ghost_boat_search.is_none() && state.ghost_villager.is_none() && state.ghost_villager_search.is_none() && state.sect.is_none() && state.sect_search.is_none() && state.statue.is_none() && state.statue_search.is_none() && state.calendar.as_ref().is_some_and(|c|c.calendar.allows(11));
    let reach=(f64::from(game.terrain_distance().max(0))*16.).min(350.);let far=if scoping {let hit=game.clip_ray(eye,direction,reach.max(81.)).map(|h|(0..3).map(|i|(h.point[i]-eye[i]).powi(2)).sum::<f64>().sqrt());living_horizon::watcher::looking_far(game.pitch,hit)}else{false};if !state.watcher_session.tick(scoping,far,quiet,roll) || reach<=100. {return;}
    let [w,h]=game.renderer.as_ref().map_or([16,9],|r|[r.config.width,r.config.height]);let aspect=f64::from(w)/f64::from(h.max(1));let high=(f64::from(game.settings.fov)*0.1/2.).to_radians();let cone=(high.tan()*aspect).atan()*0.6;let look=f64::from(game.yaw).to_radians();let mut points=Vec::new();let mut visible=Vec::new();let mut distant=Vec::new();
    for _ in 0..64 {let a=look+(scene_unit(state)*2.-1.)*cone;let distance=100.+scene_unit(state)*(reach-100.);let x=(v[0]-a.sin()*distance).floor()+0.5;let z=(v[2]+a.cos()*distance).floor()+0.5;let Some(y)=ghost_ground(game,x.floor() as i32,z.floor() as i32,v[1]) else{continue;};let p=[x,y,z];if !scene_drawn(game,v,p) || !watcher_in_scope(game,eye,direction,p,0.6) || !ghost_sight(game,eye,[x,y+1.5,z]){continue;}let i=points.len();points.push(p);let loaded=game.world.is_loaded_at(x.floor() as i32,y.floor() as i32,z.floor() as i32);visible.push(loaded);if !loaded{distant.push(i);}}
    if points.is_empty(){return;}let job=if distant.is_empty(){None}else{let targets=distant.iter().map(|&i|{let p=points[i];[p[0],p[1]+1.5,p[2]]}).collect();let start=(f64::from(game.effective_render_distance().max(0))*16.-16.).max(2.);living_horizon::distant_sight(&game.save.root,game.dim.id(),game.remote.is_some() && game.integrated.is_none(),eye,targets,start,1.)};state.watcher_search=Some(WatcherSearch{points,visible,far:distant,job,eye,started:state.tick});
}
/// Heightmap-equivalent column for flight, including water and excluding leaves.
fn glider_ground(game:&Game<'_>,x:i32,z:i32,hint:f64)->Option<f64> {
    if game.world.is_loaded_at(x,hint.floor() as i32,z){let top=game.rain_height(x,z);for y in (game.world.bottom_y()..top).rev(){if !game.world.is_loaded_at(x,y,z){return None;}let facts=game.res.facts().get(game.world.block(x,y,z));if game.res.items().block_in_tag("minecraft:leaves",facts.name.as_ref()){continue;}if facts.fluid!=horizon_items::blocks::Fluid::None || game.block_collision_shape([x,y,z]).bounds().is_some(){return Some(f64::from(y+1));}}return None;}
    let root=&game.save.root;let dim=game.dim.id();let remote=game.remote.is_some() && game.integrated.is_none();let solid=living_horizon::distant_surface(root,dim,remote,x,z).map(|(_,y,_)|y);let water=living_horizon::distant_water(root,dim,remote,x,z).map(|(_,y)|y);match (solid,water){(Some(a),Some(b))=>Some(f64::from(a.max(b))),(Some(y),None)|(None,Some(y))=>Some(f64::from(y)),(None,None)=>None}
}
fn glider_start_search(game:&Game<'_>,state:&mut State,viewer:[f64;3],eye:[f64;3]) {
    let far=f64::from(game.terrain_distance().max(0))*16.;let out=(200.+scene_unit(state)*200.).min((far-70.)/(1.2025f64).sqrt());if out<80.{return;}
    let heading=f64::from(game.yaw).to_radians()+(scene_unit(state)-0.5)*70f64.to_radians();let look=[-heading.sin(),heading.cos()];let side=if ufo_random(state)%2==0{1.}else{-1.};let across=[-look[1]*side,look[0]*side];let center=[viewer[0]+look[0]*out,viewer[2]+look[1]*out];let half=out*0.45;let start=[center[0]-across[0]*half,center[1]-across[1]*half];let end=[center[0]+across[0]*half,center[1]+across[1]*half];
    let mut crossing=[None;7];for (i,height) in crossing.iter_mut().enumerate(){let f=i as f64/6.;*height=glider_ground(game,(start[0]+(end[0]-start[0])*f).floor() as i32,(start[1]+(end[1]-start[1])*f).floor() as i32,viewer[1]);}
    let radial=[end[0]-viewer[0],end[1]-viewer[2]];let length=radial[0].hypot(radial[1]);if length<=0.{return;}let radial=[radial[0]/length,radial[1]/length];let mut hills=[(None,None);8];let mut backs=[[0.;2];8];for i in 0..8{let turn=scene_unit(state)*50f64.to_radians();let reach=20.+scene_unit(state)*30.;let dir=[radial[0]*turn.cos()+across[0]*turn.sin(),radial[1]*turn.cos()+across[1]*turn.sin()];let h=[end[0]+dir[0]*reach,end[1]+dir[1]*reach];let length=(h[0]-viewer[0]).hypot(h[1]-viewer[2]);if length<=0.{continue;}let b=[h[0]+(h[0]-viewer[0])/length*12.,h[1]+(h[1]-viewer[2])/length*12.];backs[i]=b;hills[i]=(glider_ground(game,h[0].floor() as i32,h[1].floor() as i32,viewer[1]),glider_ground(game,b[0].floor() as i32,b[1].floor() as i32,viewer[1]));}
    let Some(terrain)=living_horizon::glider::terrain(crossing,hills) else{return;};let start_y=terrain.top+22.+scene_unit(state)*36.;let end_y=(terrain.top+13.2).max(start_y-8.-scene_unit(state)*10.);let start=[start[0],start_y,start[1]];let end=[end[0],end_y,end[1]];let finish=[backs[terrain.hill][0],terrain.dive_y,backs[terrain.hill][1]];
    let mut visible=[false;5];let mut distant=Vec::new();let mut points=[[0.;3];5];for i in 0..5{let f=(i as f64+0.5)/5.;let p=[0,1,2].map(|n|start[n]+(end[n]-start[n])*f);points[i]=p;if !ghost_sight(game,eye,p){continue;}if game.world.is_loaded_at(p[0].floor() as i32,p[1].floor() as i32,p[2].floor() as i32){visible[i]=true;}else{distant.push(i);}}
    let job=if distant.is_empty(){None}else{let targets=distant.iter().map(|&i|points[i]).collect();let start=(f64::from(game.effective_render_distance().max(0))*16.-16.).max(2.);living_horizon::distant_sight(&game.save.root,game.dim.id(),game.remote.is_some() && game.integrated.is_none(),eye,targets,start,1.)};state.glider_search=Some(GliderSearch{start,end,finish,visible,far:distant,job,eye,started:state.tick});
}
fn tick_glider(game:&Game<'_>,state:&mut State,viewer:horizon_core::geometry::Vec3) {
    if !living_horizon::easter_eggs_enabled() || state.world.1!="minecraft:overworld" {state.glider=None;if state.glider_search.as_ref().is_some_and(|s|s.job.as_ref().is_none_or(|j|j.is_finished())){state.glider_search=None;}return;}
    let v=[viewer.x,viewer.y,viewer.z];let Some((eye,_))=game.aim() else{return;};
    if let Some(scene)=state.glider.as_mut(){let p=scene.animation.frame().position;let active=scene.animation.tick(v,scene_drawn(game,v,p),!game.dark_outside());if active{update_glider_player(&mut scene.mob,scene.animation.frame());}else{state.glider=None;}return;}
    if let Some(mut search)=state.glider_search.take(){if let Some(job)=search.job.take(){if !job.is_finished(){search.job=Some(job);state.glider_search=Some(search);return;}let Ok(results)=job.join() else{return;};for (i,&index) in search.far.iter().enumerate(){search.visible[index]=results.get(i)==Some(&Some(true));}}
        if state.tick.saturating_sub(search.started)>400 || game.dark_outside() || !state.calendar.as_ref().is_some_and(|c|c.calendar.allows(12)) || (0..3).map(|i|(eye[i]-search.eye[i]).powi(2)).sum::<f64>()>4. || search.visible.iter().filter(|x|**x).count()<2 {return;}
        let roll=ufo_random(state) as u32;let Some(animation)=living_horizon::glider::Glider::begin(search.start,search.end,search.finish,roll,false) else{return;};let skin=(ufo_random(state)%18) as u8;let Some(mob)=glider_player(game,animation.frame(),skin) else{return;};let roll=ufo_random(state) as u32;let Some(calendar)=state.calendar.as_mut() else{return;};if let Err(error)=calendar.shown(roll){eprintln!("Living Horizon: could not save calendar history: {error}");state.calendar=None;return;}state.glider=Some(GliderScene{animation,mob});return;
    }
    state.glider_idle=state.glider_idle.saturating_add(1);if state.glider_idle<=6000 || state.lanterns.is_some() || state.lanterns_search.is_some() || game.dark_outside() || (state.sea.is_some() || state.sea_search.is_some() || state.lost_pet.is_some() || state.pet_search.is_some() || state.herd.is_some() || state.herd_search.is_some() || state.ufo.is_some()) || state.pass.is_some() || state.bigfoot.is_some() || state.forest_search.is_some() || state.ghost_boat.is_some() || state.ghost_boat_search.is_some() || state.ghost_villager.is_some() || state.ghost_villager_search.is_some() || state.sect.is_some() || state.sect_search.is_some() || state.statue.is_some() || state.statue_search.is_some() || state.watcher.is_some() || state.watcher_search.is_some() || !state.calendar.as_ref().is_some_and(|c|c.calendar.allows(12)) || ufo_random(state)%72000!=0{return;}state.glider_idle=0;glider_start_search(game,state,v,eye);
}
fn tick_lanterns(game:&Game<'_>,state:&mut State,viewer:horizon_core::geometry::Vec3) {
    if !living_horizon::easter_eggs_enabled() || state.world.1!="minecraft:overworld" {state.lanterns=None;if state.lanterns_search.as_ref().is_some_and(|s|s.job.as_ref().is_none_or(|j|j.is_finished())){state.lanterns_search=None;}return;}
    let v=[viewer.x,viewer.y,viewer.z];let Some((eye,_))=game.aim() else{return;};if let Some(scene)=state.lanterns.as_mut(){let center=scene.center();if !scene.tick(v,scene_drawn(game,v,center),!game.dark_outside()){state.lanterns=None;}return;}
    if let Some(mut search)=state.lanterns_search.take(){if let Some(job)=search.job.take(){if !job.is_finished(){search.job=Some(job);state.lanterns_search=Some(search);return;}let Ok(results)=job.join() else{return;};for (i,&index) in search.far.iter().enumerate(){search.visible[index]=results.get(i)==Some(&Some(true));}}
        if state.tick.saturating_sub(search.started)>400 || !game.dark_outside() || !state.calendar.as_ref().is_some_and(|c|c.calendar.allows(13)) || (0..3).map(|i|(eye[i]-search.eye[i]).powi(2)).sum::<f64>()>4. {return;}
        let mut chosen:Vec<_>=search.villages.iter().zip(&search.visible).filter_map(|(p,seen)|(*seen && scene_drawn(game,v,*p) && ghost_sight(game,eye,[p[0],p[1]+30.,p[2]])).then_some(*p)).collect();if chosen.is_empty(){return;}if !search.all {chosen.truncate(1);}let center=chosen[0];let wind_angle=scene_unit(state)*std::f64::consts::TAU;let speed=0.025+scene_unit(state)*0.02;let wind=[wind_angle.cos()*speed,wind_angle.sin()*speed];let mut specs=Vec::with_capacity(chosen.len()*search.each);
        for village in chosen {for i in 0..search.each {let angle=scene_unit(state)*std::f64::consts::TAU;let offset=scene_unit(state).sqrt()*12.5;let x=village[0]+angle.cos()*offset;let z=village[2]+angle.sin()*offset;let ground=glider_ground(game,x.floor() as i32,z.floor() as i32,village[1]).filter(|y|(y-village[1]).abs()<12.).unwrap_or(village[1]);let y=ground+1.5+scene_unit(state)*2.;let ceiling=120.+scene_unit(state)*80.;let phase=(scene_unit(state)*6.28) as f32;let green=(150.+scene_unit(state)*55.) as f32;let delay=((i as f64+scene_unit(state))*400./search.each as f64) as u32;let climb=1000+(ufo_random(state)%501) as u32;specs.push(living_horizon::lanterns::Lantern{origin:[x,y,z],ceiling,phase,green,delay,climb});}}
        let Some(scene)=living_horizon::lanterns::Lanterns::begin(center,specs,wind,false) else{return;};let roll=ufo_random(state) as u32;let Some(calendar)=state.calendar.as_mut() else{return;};if let Err(error)=calendar.shown(roll){eprintln!("Living Horizon: could not save calendar history: {error}");state.calendar=None;return;}state.lanterns=Some(scene);return;
    }
    state.lanterns_idle=state.lanterns_idle.saturating_add(1);if state.lanterns_idle<=6000 || !game.dark_outside() || (state.sea.is_some() || state.sea_search.is_some() || state.lost_pet.is_some() || state.pet_search.is_some() || state.herd.is_some() || state.herd_search.is_some() || state.ufo.is_some()) || state.pass.is_some() || state.bigfoot.is_some() || state.forest_search.is_some() || state.ghost_boat.is_some() || state.ghost_boat_search.is_some() || state.ghost_villager.is_some() || state.ghost_villager_search.is_some() || state.sect.is_some() || state.sect_search.is_some() || state.statue.is_some() || state.statue_search.is_some() || state.watcher.is_some() || state.watcher_search.is_some() || state.glider.is_some() || state.glider_search.is_some() || !state.calendar.as_ref().is_some_and(|c|c.calendar.allows(13)) || ufo_random(state)%72000!=0{return;}state.lanterns_idle=0;
    let reach=(f64::from(game.terrain_distance().max(0))*16.).min(400.);let markers=village_centers(game,state,v,reach);let mut villages=living_horizon::lanterns::villages(&markers,v,reach);for i in (1..villages.len()).rev(){let j=(ufo_random(state) as usize)%(i+1);villages.swap(i,j);}villages.truncate(6);let all=ufo_random(state)%2==0;let each=if all {20+(ufo_random(state)%21) as usize}else{30+(ufo_random(state)%31) as usize};let mut points=Vec::new();let mut visible=Vec::new();let mut distant=Vec::new();
    for mark in villages {let Some(y)=glider_ground(game,mark[0].floor() as i32,mark[2].floor() as i32,mark[1]) else{continue;};let p=[mark[0],y,mark[2]];if !scene_drawn(game,v,p) || !ghost_sight(game,eye,[p[0],p[1]+30.,p[2]]){continue;}let i=points.len();points.push(p);let loaded=game.world.is_loaded_at(p[0].floor() as i32,p[1].floor() as i32,p[2].floor() as i32);visible.push(loaded);if !loaded{distant.push(i);}}
    if points.is_empty(){return;}let job=if distant.is_empty(){None}else{let targets=distant.iter().map(|&i|{let p=points[i];[p[0],p[1]+30.,p[2]]}).collect();let start=(f64::from(game.effective_render_distance().max(0))*16.-16.).max(2.);living_horizon::distant_sight(&game.save.root,game.dim.id(),game.remote.is_some() && game.integrated.is_none(),eye,targets,start,1.)};state.lanterns_search=Some(LanternSearch{villages:points,visible,far:distant,job,eye,started:state.tick,all,each});
}
fn journal_path(game: &Game<'_>, dimension: &str) -> Option<std::path::PathBuf> {
    use horizon_client::server_terrain::level_dir;
    if let Some(server) = &game.integrated {
        let root = server.call(|server| server.world_root.clone())?;
        if root.as_os_str().is_empty() {
            return None;
        }
        return Some(
            level_dir(&root.join("data/livinghorizon"), "local", 0, dimension)
                .join("memories.lhjournal"),
        );
    }
    let remote = game.remote.as_ref()?;
    if !remote.external_server
        || game.options.split_guest
        || remote
            .session
            .address
            .starts_with(horizon_client::net::FRIEND)
    {
        return None;
    }
    let root = game
        .options
        .game_dir
        .clone()
        .or_else(|| std::env::current_dir().ok())?;
    Some(
        level_dir(
            &root.join("livinghorizon/mobs"),
            &remote.session.address,
            remote.hashed_seed,
            dimension,
        )
        .join("memories.lhjournal"),
    )
}

fn restore(game: &Game<'_>, state: &mut State) {
    let Some(path) = state.journal.as_ref() else {
        return;
    };
    let revisions = match living_horizon::journal::read(path) {
        Ok(r) => r,
        Err(error) => {
            eprintln!("Living Horizon: could not read memory history: {error}");
            state.journal_blocked = true;
            return;
        }
    };
    state.journal_blocked = revisions.damaged;
    if revisions.damaged {
        eprintln!(
            "Living Horizon: memory history has a damaged tail; using its last complete revision and leaving it untouched"
        );
    }
    let Some(bytes) = revisions.current else {
        return;
    };
    state.had_revision = true;
    let Some(saved) = living_horizon::snapshot::decode(&bytes) else {
        eprintln!(
            "Living Horizon: the latest memory revision is not understood; leaving it untouched"
        );
        state.journal_blocked = true;
        return;
    };
    let mut entries = Vec::new();
    let mut boats = Vec::new();
    for saved in saved {
        if let Some(kind) = living_horizon::boats::Kind::from_entity_id(&saved.kind) {
            boats.push((
                saved.id,
                BoatPicture {
                    kind,
                    position: saved.position,
                    yaw: saved.yaw,
                    light: saved.light,
                    underwater: saved.variant != 0,
                },
            ));
            continue;
        }
        let Some(kind) = game.res.mob_types().get(&saved.kind).cloned() else {
            // Do not save an incomplete projection over a revision whose mod is absent.
            state.journal_blocked = true;
            eprintln!(
                "Living Horizon: a remembered mob type is unavailable; leaving its history untouched"
            );
            continue;
        };
        let [x, y, z] = saved.position;
        let mut mob = if let Some(bytes) = &saved.nbt {
            let parsed = horizon_core::nbt::read_network(bytes, horizon_core::nbt::Limits::saved())
                .ok()
                .filter(|(_, used)| *used == bytes.len())
                .and_then(|(tag, _)| {
                    if horizon_client::entity_nbt::kind(&tag).as_deref()
                        != Some(saved.kind.as_str())
                    {
                        return None;
                    }
                    horizon_client::entity_nbt::mob_from_nbt_remote(
                        &tag,
                        game.res.mob_types(),
                        0,
                        Some(game.pack.assets.registry),
                    )
                });
            let Some(mob) = parsed else {
                state.journal_blocked = true;
                eprintln!(
                    "Living Horizon: remembered mob data cannot be restored; leaving its history untouched"
                );
                continue;
            };
            mob
        } else {
            Mob::new_remote(
                0,
                kind,
                horizon_core::geometry::Vec3::new(x, y, z),
                saved.yaw,
            )
        };
        mob.position = horizon_core::geometry::Vec3::new(x, y, z);
        mob.previous = mob.position;
        mob.body_yaw = saved.yaw;
        mob.previous_body_yaw = saved.yaw;
        mob.head_yaw = saved.head_yaw;
        mob.previous_head_yaw = saved.head_yaw;
        mob.head_pitch = saved.head_pitch;
        mob.previous_head_pitch = saved.head_pitch;
        mob.extra.passenger = saved.passenger;
        mob.extra.age = saved.age;
        mob.extra.variant = saved.variant;
        mob.extra.variant2 = saved.variant2;
        mob.extra.color = saved.color;
        let seed = ((saved.id[0] as u32 as u64) << 32) | saved.id[3] as u32 as u64;
        let plan = saved
            .ground
            .and_then(|g| living_horizon::paths::Plan::choose(g, mob.dims().0, seed));
        entries.push((
            saved.id,
            Picture {
                mob,
                light: saved.light,
                plan,
                anchor_yaw: saved.yaw,
                anchor_head: saved.head_yaw,
                anchor_pitch: saved.head_pitch,
                nbt: saved.nbt,
                seen_at_ms: saved.seen_at_ms,
            },
        ));
    }
    state.memories.update(0, entries, |_| false);
    state.boat_memories.update(0, boats, |_| false);
}

/// Take the last visible direct mount; an unknown plugin seat is not guessed.
fn observed_mount(game: &Game<'_>, rider: &Mob) -> Option<SeenMount> {
    let id =
        crate::game::remote::living_horizon_profiles::vehicle(game.remote.as_ref()?, rider.id)?;
    let uuid = game.persist.uuids.get(&id).copied();
    if let Some(boat) = game.boats.iter().find(|boat| boat.id == id) {
        return Some(SeenMount {
            kind: boat.entity_type(),
            position: [boat.position.x, boat.position.y, boat.position.z],
            yaw: boat.yaw,
            uuid,
            mob: None,
            raw: None,
        });
    }
    if let Some(cart) = game
        .carts
        .iter()
        .find(|cart| cart.id == id && cart.kind.id() == "minecraft:minecart")
    {
        return Some(SeenMount {
            kind: cart.kind.id().to_owned(),
            position: [cart.position.x, cart.position.y, cart.position.z],
            yaw: cart.yaw,
            uuid,
            mob: None,
            raw: None,
        });
    }
    let mob = game
        .mobs
        .iter()
        .find(|mob| mob.id == id && mob.health > 0.0 && &*mob.kind.id != "minecraft:player")?;
    Some(SeenMount {
        kind: mob.kind.id.to_string(),
        position: [mob.position.x, mob.position.y, mob.position.z],
        yaw: mob.body_yaw,
        uuid,
        mob: Some(mob.clone()),
        raw: game.persist.raw.get(&id).cloned(),
    })
}

fn save_observed_mount(
    game: &Game<'_>,
    rider: &living_horizon::protocol::Player,
    mount: &SeenMount,
) -> Option<(living_horizon::protocol::Mount, Option<u128>)> {
    if !mount.position.iter().all(|n| n.is_finite()) || !mount.yaw.is_finite() {
        return None;
    }
    let seat = living_horizon::boats::seat_offset(rider.position, mount.position, mount.yaw);
    if !seat.iter().all(|n| n.is_finite()) || seat.iter().any(|n| n.abs() > 16.0) {
        return None;
    }
    let nbt = if let Some(mob) = &mount.mob {
        let uuid = mount.uuid.unwrap_or([0; 4]);
        let tag = horizon_client::entity_nbt::mob_to_nbt(
            mob,
            uuid,
            mount.raw.as_ref(),
            Some(game.pack.assets.registry),
            |other| game.persist.uuid_of(other),
        );
        let text = horizon_world::snbt_text::to_snbt(&tag);
        if text.len() > 65535 {
            return None;
        }
        let (parsed, used) = horizon_core::nbt::parse_snbt(&text).ok()?;
        if used != text.len()
            || horizon_client::entity_nbt::mob_from_nbt_remote(
                &parsed,
                game.res.mob_types(),
                u32::MAX - 1,
                None,
            )
            .is_none()
        {
            return None;
        }
        text
    } else {
        "{}".to_owned()
    };
    let vehicle = mount.uuid.map(|words| {
        words
            .into_iter()
            .fold(0u128, |n, word| (n << 32) | u128::from(word as u32))
    });
    Some((
        living_horizon::protocol::Mount {
            kind: mount.kind.clone(),
            nbt,
            seat,
            yaw: mount.yaw,
            rider_yaw: rider.yaw - mount.yaw,
        },
        vehicle,
    ))
}

/// Encode only at logout, keeping item serialization off the per-tick path.
fn observed_look(
    game: &Game<'_>,
    equipment: &horizon_items::equipment::Equipment,
    textures: Option<&horizon_client::skins::Textures>,
) -> Option<living_horizon::protocol::Look> {
    let mut gear = Vec::with_capacity(6);
    for slot in 0..6 {
        let text = if let Some(stack) = equipment.get(slot) {
            let tag = horizon_items::item_nbt::item_to_nbt_with_items(stack, game.res.items());
            let restored = horizon_items::item_nbt::item_from_nbt_in(
                &tag,
                &game.res.items().component_defaults,
            )?;
            if !stack.matches_saved(&restored) {
                return None;
            }
            horizon_world::snbt_text::to_snbt(&tag)
        } else {
            String::new()
        };
        if text.len() > 8000 {
            return None;
        }
        gear.push(text);
    }
    Some(living_horizon::protocol::Look {
        textures: textures.map(horizon_client::skins::pack),
        signature: None,
        gear,
        mca: None,
    })
}

/// A player-info removal is a logout; a disappearing entity alone may only have left range.
fn observe_player_presence(game: &Game<'_>, state: &mut State) {
    let Some(names) = game.remote_online_names() else {
        return;
    };
    let own = game
        .remote
        .as_ref()
        .map(|remote| remote.profile_name.as_str());
    let observations = game
        .mobs
        .iter()
        .filter_map(|mob| {
            let name = game.remote_player_name(mob.id)?;
            if own.is_some_and(|own| own.eq_ignore_ascii_case(name)) || mob.health <= 0.0 {
                return None;
            }
            let p = mob.position;
            if ![p.x, p.y, p.z].iter().all(|n| n.is_finite()) || !mob.yaw.is_finite() {
                return None;
            }
            let textures = game.remote_player_uuid(mob.id).and_then(|id| {
                crate::game::remote::living_horizon_profiles::textures(game.remote.as_ref()?, id)
            });
            let record = living_horizon::protocol::Player {
                name: name.to_owned(),
                position: [p.x, p.y, p.z],
                yaw: mob.yaw,
                dimension: state.world.1.clone(),
                online: false,
                riding: false,
                vehicle: None,
                mount: None,
                look: None,
                last_seen: 0,
                test: false,
                gliding: false,
                pitch: 0.,
            };
            Some((
                name.to_owned(),
                SeenPlayer {
                    hidden_model_parts: mob.extra.hidden_model_parts,
                    record,
                    skin: mob.skin.clone(),
                    slim: mob.slim,
                    cape: mob.cape.clone(),
                    equipment: mob.extra.equipment.clone(),
                    textures,
                    mount: observed_mount(game, mob),
                },
            ))
        })
        .take(2048)
        .collect::<Vec<_>>();
    let (arrived, departed) = state.presence.update(names, observations);
    for name in arrived {
        state.offline_dirty |= state.offline_book.wake(&name);
        state
            .offline_players
            .retain(|other, _| !other.eq_ignore_ascii_case(&name));
    }
    let mut visuals = Vec::new();
    for mut seen in departed {
        seen.record.look = observed_look(game, &seen.equipment, seen.textures.as_ref());
        if let Some((mount, vehicle)) = seen
            .mount
            .as_ref()
            .and_then(|mount| save_observed_mount(game, &seen.record, mount))
        {
            seen.record.riding = true;
            seen.record.mount = Some(mount);
            seen.record.vehicle = vehicle;
        }
        seen.record.last_seen = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()
            .and_then(|d| i64::try_from(d.as_millis()).ok())
            .unwrap_or(0);
        state.offline_dirty |= state.offline_book.observe(seen.record.clone());
        visuals.push(seen);
    }
    if visuals.is_empty() {
        return;
    }
    rebuild_offline(game, state);
    // The local texture atlas and item stacks remain available during this session.
    for seen in visuals {
        if let Some((_, picture)) = state
            .offline_players
            .iter_mut()
            .find(|(name, _)| name.eq_ignore_ascii_case(&seen.record.name))
        {
            picture.mob.extra.hidden_model_parts = seen.hidden_model_parts;
            picture.mob.skin = seen.skin;
            picture.mob.slim = seen.slim;
            picture.mob.cape = seen.cape;
            picture.mob.extra.equipment = seen.equipment;
        }
    }
}

fn restore_offline(game: &Game<'_>, state: &mut State) {
    let Some(path) = state.offline_journal.as_ref() else {
        return;
    };
    let versions = match living_horizon::journal::read(path) {
        Ok(v) => v,
        Err(error) => {
            eprintln!("Living Horizon: could not read offline player history: {error}");
            state.offline_blocked = true;
            return;
        }
    };
    if versions.damaged {
        state.offline_blocked = true;
    }
    let Some(data) = versions.current else {
        return;
    };
    let Some(players) = living_horizon::offline_store::decode(&data) else {
        eprintln!("Living Horizon: offline player history is not understood; leaving it untouched");
        state.offline_blocked = true;
        return;
    };
    state.offline_book = living_horizon::offline_store::Book::from_saved(players);
    rebuild_offline(game, state);
    state.offline_dirty = false;
}

fn rebuild_offline(game: &Game<'_>, state: &mut State) {
    let players = state.offline_book.visible();
    update_players(
        game,
        state,
        living_horizon::protocol::Players {
            offline: true,
            part: Some((0, 1)),
            listed: true,
            players,
        },
    );
}

fn append_offline(path: &std::path::Path, data: &[u8]) -> std::io::Result<bool> {
    let before = living_horizon::journal::read(path)?;
    if before.damaged {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "damaged offline history",
        ));
    }
    let previous = match before.current {
        Some(value) => value,
        None => {
            let empty = living_horizon::offline_store::encode(&[])
                .ok_or_else(|| std::io::Error::other("cannot encode empty offline history"))?;
            living_horizon::journal::append(path, &empty)?;
            empty
        }
    };
    let wrote = living_horizon::journal::append(path, data)?;
    let after = living_horizon::journal::read(path)?;
    if after.damaged
        || after.current.as_deref() != Some(data)
        || (previous != data && after.previous.as_deref() != Some(previous.as_slice()))
    {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "offline history readback failed",
        ));
    }
    Ok(wrote)
}

fn persist_offline(state: &mut State, wait: bool) {
    state.appearances.save(wait);
    if let Some(job) = state.offline_save_job.take() {
        if !wait && !job.is_finished() {
            state.offline_save_job = Some(job);
            return;
        }
        match job.join() {
            Ok(Ok(_)) => {}
            Ok(Err(error)) => {
                eprintln!("Living Horizon: could not save offline player history: {error}");
                state.offline_blocked = true;
            }
            Err(_) => {
                eprintln!("Living Horizon: offline player writer stopped unexpectedly");
                state.offline_blocked = true;
            }
        }
    }
    if state.offline_blocked || !state.offline_dirty {
        return;
    }
    let Some(path) = state.offline_journal.clone() else {
        return;
    };
    let Some(data) = living_horizon::offline_store::encode(&state.offline_book.saved()) else {
        eprintln!("Living Horizon: could not encode offline player history; leaving it untouched");
        state.offline_blocked = true;
        return;
    };
    state.offline_dirty = false;
    if wait {
        if let Err(error) = append_offline(&path, &data) {
            eprintln!("Living Horizon: could not save offline player history: {error}");
            state.offline_blocked = true;
        }
    } else {
        state.offline_save_job = Some(std::thread::spawn(move || append_offline(&path, &data)));
    }
}

fn persist(state: &mut State, wait: bool) {
    persist_offline(state, wait);
    if let Some(job) = state.save_job.take() {
        if !wait && !job.is_finished() {
            state.save_job = Some(job);
            return;
        }
        match job.join() {
            Ok(Ok(wrote)) => state.had_revision |= wrote,
            Ok(Err(error)) => {
                eprintln!("Living Horizon: could not save memory history: {error}");
                state.journal_blocked = true;
            }
            Err(_) => {
                eprintln!("Living Horizon: memory writer stopped unexpectedly");
                state.journal_blocked = true;
            }
        }
    }
    if state.journal_blocked {
        return;
    }
    let Some(path) = state.journal.clone() else {
        return;
    };
    let mut saved: Vec<_> = state
        .memories
        .iter()
        .map(|(id, picture)| {
            let mob = &picture.mob;
            let p = picture
                .plan
                .as_ref()
                .map_or([mob.position.x, mob.position.y, mob.position.z], |plan| {
                    plan.origin()
                });
            living_horizon::snapshot::SavedMob {
                id: *id,
                kind: mob.kind.id.to_string(),
                position: p,
                yaw: picture.anchor_yaw,
                head_yaw: picture.anchor_head,
                head_pitch: picture.anchor_pitch,
                age: mob.extra.age,
                variant: mob.extra.variant,
                variant2: mob.extra.variant2,
                color: mob.extra.color,
                light: picture.light,
                ground: picture.plan.as_ref().map(|plan| plan.ground().clone()),
                passenger: mob.extra.passenger,
                nbt: picture.nbt.clone(),
                seen_at_ms: picture.seen_at_ms,
            }
        })
        .collect();
    saved.extend(
        state
            .boat_memories
            .iter()
            .map(|(id, boat)| living_horizon::snapshot::SavedMob {
                id: *id,
                kind: boat.kind.entity_id(),
                position: boat.position,
                yaw: boat.yaw,
                head_yaw: boat.yaw,
                head_pitch: 0.0,
                age: 0,
                variant: u8::from(boat.underwater),
                variant2: 0,
                color: 0,
                light: boat.light,
                ground: None,
                passenger: false,
                nbt: None,
                seen_at_ms: 0,
            }),
    );
    if saved.is_empty() && !state.had_revision {
        return;
    }
    let Some(data) = living_horizon::snapshot::encode(&mut saved) else {
        eprintln!("Living Horizon: could not encode memory history");
        return;
    };
    if wait {
        match living_horizon::journal::append(&path, &data) {
            Ok(wrote) => state.had_revision |= wrote,
            Err(error) => {
                eprintln!("Living Horizon: could not save memory history: {error}");
                state.journal_blocked = true;
            }
        }
    } else {
        state.save_job = Some(std::thread::spawn(move || {
            living_horizon::journal::append(&path, &data)
        }));
    }
}

/// Sample one loaded column using the same clearance and collision rules as local paths.
fn sample_loaded_column(
    game: &Game<'_>,
    x: i32,
    z: i32,
    reference_y: f64,
    clearance: i32,
) -> Option<f64> {
    use horizon_items::blocks::Fluid;
    let by = reference_y.floor() as i32;
    if !game.world.is_loaded_at(x, by, z) {
        return None;
    }
    let mut open = 0;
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
        if open >= clearance {
            let top = y as f64 + bounds.map_or(1.0, |b| b.max_position().y);
            let gap = (top - reference_y).abs();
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
    best.is_finite().then_some(best)
}

fn sample_ground(
    game: &Game<'_>,
    mob: &Mob,
    loaded_only: bool,
) -> Option<living_horizon::paths::Ground> {
    use horizon_items::blocks::Fluid;
    let p = mob.position;
    let origin = [p.x, p.y, p.z];
    let clearance = mob.dims().1.ceil().max(2.0);
    if !clearance.is_finite() || clearance > 16.0 {
        return None;
    }
    let clearance = clearance as i32;
    let mut heights = [f64::NAN; 17 * 17];
    let (bx, by, bz) = (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
    for i in 0..17 {
        for j in 0..17 {
            let x = bx + i as i32 - 8;
            let z = bz + j as i32 - 8;
            if !game.world.is_loaded_at(x, by, z) {
                if loaded_only {
                    continue;
                }
                if let Some((state, top)) = living_horizon::distant_ground(
                    &game.save.root,
                    game.dim.id(),
                    game.remote.is_some() && game.integrated.is_none(),
                    x,
                    z,
                    p.y,
                    clearance,
                ) {
                    let facts = game
                        .res
                        .facts()
                        .get(horizon_world::registry::BlockStateId(state));
                    if facts.full_collision
                        && facts.fluid == Fluid::None
                        && !facts.classes.iter().any(|c| c.ends_with("LeavesBlock"))
                    {
                        heights[i * 17 + j] = f64::from(top);
                    }
                }
                continue;
            }
            heights[i * 17 + j] =
                sample_loaded_column(game, x, z, p.y, clearance).unwrap_or(f64::NAN);
        }
    }
    let own = 8 * 17 + 8;
    if !heights[own].is_finite() || (heights[own] - p.y).abs() > 0.6 {
        if loaded_only {
            return None;
        }
        heights[own] = p.y;
    }
    Some(living_horizon::paths::Ground { origin, heights })
}

fn ground_plan(
    game: &Game<'_>,
    mob: &Mob,
    id: [i32; 4],
    loaded_only: bool,
) -> Option<living_horizon::paths::Plan> {
    let ground = sample_ground(game, mob, loaded_only)?;
    let seed = ((id[0] as u32 as u64) << 32) | id[3] as u32 as u64;
    living_horizon::paths::Plan::choose(ground, mob.dims().0, seed)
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
    let mut path_budget = 2;
    let mut received_mobs = false;
    for report in living_horizon::take_reports() {
        let mut report = match report {
            living_horizon::Report::Mobs(report) => report,
            living_horizon::Report::Players(report) => {
                update_players(game, state, report);
                continue;
            }
        };
        if report.dimension != state.world.1 {
            continue;
        }
        // Ignore the stale report before it can recreate a standing figure.
        // Player updates and reports for other dimensions do not advance this.
        received_mobs = true;
        if !state.departed.is_empty() {
            report.mobs.retain(|entry| !state.departed.contains_key(&uuid_words(entry.id)));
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
        state.shared_boats.retain(|id, picture| {
            let [px, _, pz] = picture.position;
            ids.contains(id) || report.radius < 0.0 || (px - x).powi(2) + (pz - z).powi(2) > radius2
        });
        for entry in report.mobs.into_iter().take(2048) {
            if entry.dimension != state.world.1 {
                continue;
            }
            if let Some(kind) = living_horizon::boats::Kind::from_wire(entry.kind) {
                let id = uuid_words(entry.id);
                let previous = state
                    .shared_boats
                    .get(&id)
                    .or_else(|| state.boat_memories.get(&id));
                let yaw = previous.map_or(0.0, |p| p.yaw);
                state.shared_boats.insert(
                    id,
                    BoatPicture {
                        kind,
                        position: entry.position,
                        yaw,
                        light: 240,
                        underwater: previous.is_some_and(|p| p.underwater),
                    },
                );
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
            let mut anchor_head = mob.head_yaw;
            let mut anchor_pitch = mob.head_pitch;
            if let Some(previous) = previous {
                anchor_head = previous.anchor_head;
                anchor_pitch = previous.anchor_pitch;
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
            if plan.is_none()
                && path_budget > 0
                && !state
                    .path_retry
                    .get(&id)
                    .is_some_and(|until| *until > state.tick)
            {
                path_budget -= 1;
                plan = ground_plan(game, &mob, id, false);
                if plan.is_some() {
                    state.path_retry.remove(&id);
                } else {
                    state.path_retry.insert(id, state.tick + 200);
                }
            }
            state.shared.insert(
                id,
                Picture {
                    anchor_yaw,
                    anchor_head,
                    anchor_pitch,
                    mob,
                    light: 240,
                    plan,
                    nbt: previous.and_then(|p| p.nbt.clone()),
                    seen_at_ms: previous.map_or(0,|p|p.seen_at_ms),
                },
            );
        }
        if state.shared_boats.len() > 2048 {
            if let Some(viewer) = &game.player {
                let mut entries: Vec<_> = state.shared_boats.drain().collect();
                entries.sort_by(|(_, a), (_, b)| {
                    let d = |p: &BoatPicture| {
                        (p.position[0] - viewer.position.x).powi(2)
                            + (p.position[2] - viewer.position.z).powi(2)
                    };
                    d(a).total_cmp(&d(b))
                });
                state.shared_boats.extend(entries.into_iter().take(2048));
            }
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
    if received_mobs {
        state.departed.clear();
    }
}

fn update_players(game: &Game<'_>, state: &mut State, report: living_horizon::protocol::Players) {
    let offline = report.offline;
    if !offline {
        state.last_player_news = Some(state.tick);
    }
    let mut players = if offline {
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
    if offline {
        let own = game
            .remote
            .as_ref()
            .map(|remote| remote.profile_name.as_str());
        players.retain(|p| own.is_none_or(|name| !name.eq_ignore_ascii_case(&p.name)));
        let online_recent = state
            .last_player_news
            .is_some_and(|last| state.tick.saturating_sub(last) < 60);
        players.retain(|p| {
            !online_recent
                || !state
                    .online_players
                    .keys()
                    .any(|name| name.eq_ignore_ascii_case(&p.name))
        });
        state.offline_dirty |= state.offline_book.merge(players);
        players = state.offline_book.visible();
    } else {
        for p in &players {
            if p.online {
                state.offline_dirty |= state.offline_book.wake(&p.name);
                state
                    .offline_players
                    .retain(|name, _| !name.eq_ignore_ascii_case(&p.name));
            }
        }
    }
    let Some(kind) = game.res.player_type().clone() else {
        return;
    };
    let own_name = game
        .remote
        .as_ref()
        .map(|remote| remote.profile_name.as_str());
    let mut previous = if offline {
        std::mem::take(&mut state.offline_players)
    } else {
        std::mem::take(&mut state.online_players)
    };
    let other = if offline {
        &state.online_players
    } else {
        &state.offline_players
    };
    let mut pictures = HashMap::new();
    for player in players.into_iter().take(2048) {
        if player.dimension != state.world.1 || own_name == Some(player.name.as_str()) {
            continue;
        }
        let prior = previous
            .remove(&player.name)
            .or_else(|| other.get(&player.name).cloned());
        let mut picture = prior.unwrap_or_else(|| {
            let [x, y, z] = player.position;
            // This visual copy must never be mistaken for the local player's model.
            let mob = Mob::new_remote(
                u32::MAX,
                kind.clone(),
                horizon_core::geometry::Vec3::new(x, y, z),
                player.yaw,
            );
            let motion = living_horizon::player_motion::Motion::new(
                player.position,
                player.yaw,
                player.pitch,
                player.gliding,
            );
            FarPlayer {
                remembered: false,
                mob,
                light: 240,
                motion,
                textures: None,
                mount: None,
                mount_life: None,
                air_life: None,
                resting: None,
                reported_riding: false,
                guard: None,
                strike: None,
                gaze: None,
                fishing: None,
                fuses: Default::default(),
                flight: None,
            }
        });
        picture.remembered = offline && !player.test;
        picture.reported_riding = player.riding;
        let changed = if offline {
            match &mut picture.resting {
                Some(resting) => resting.report(player.position),
                slot @ None => {
                    *slot = Some(living_horizon::resting::Resting::new(player.position));
                    true
                }
            }
        } else {
            release_guard(&mut picture.mob, &mut picture.guard);
            release_strike(&mut picture.mob, &mut picture.strike);
            picture.resting = None;
            // A sleeping visual copy can become an online player between reports.
            picture.mob.extra.ints[1] = 0;
            true
        };
        if changed || !player.riding || !offline { picture.mount_life = None; picture.air_life = None; }
        if changed || player.riding { release_fishing(&mut picture); picture.flight=None; picture.fuses=Default::default(); }
        if !player.riding {
            picture.mount = None;
        } else if let Some(mount) = &player.mount {
            let kind = if let Some(kind) = living_horizon::boats::Kind::from_entity_id(&mount.kind)
            {
                Some(MountKind::Boat(kind))
            } else if mount.kind == "minecraft:minecart" {
                Some(MountKind::Cart)
            } else if mount.nbt.len() <= 65535 {
                let text = mount.nbt.trim();
                horizon_core::nbt::parse_snbt(text)
                    .ok()
                    .and_then(|(mut tag, used)| {
                        if used != text.len() {
                            return None;
                        }
                        let horizon_core::nbt::Tag::Compound(ref mut fields) = tag else {
                            return None;
                        };
                        fields.insert(
                            "id".into(),
                            horizon_core::nbt::Tag::String(mount.kind.as_str().into()),
                        );
                        horizon_client::entity_nbt::mob_from_nbt_remote(
                            &tag,
                            game.res.mob_types(),
                            u32::MAX - 1,
                            None,
                        )
                        .map(MountKind::Mob)
                    })
            } else {
                None
            };
            let preserve_yaw = if offline && !changed { picture.mount.as_ref().filter(|old| match (&old.kind,&kind) { (MountKind::Mob(a),Some(MountKind::Mob(b))) => a.kind.id == b.kind.id, (MountKind::Boat(a),Some(MountKind::Boat(b))) => a == b, _ => false }).map(|m| m.yaw) } else { None };
            if offline && preserve_yaw.is_none() { picture.mount_life = None; picture.air_life = None; }
            picture.mount = kind.map(|kind| PlayerMount {
                kind,
                vehicle: player.vehicle.map(uuid_words),
                seat: mount.seat,
                yaw: preserve_yaw.unwrap_or(mount.yaw),
                rider_yaw: mount.rider_yaw,
            });
        } else if let Some(mount) = &mut picture.mount {
            mount.vehicle = player.vehicle.map(uuid_words).or(mount.vehicle);
        }
        picture.mob.extra.passenger = player.riding;
        if let Some(look) = &player.look {
            // Living Horizon sends MAINHAND, OFFHAND, FEET, LEGS, CHEST, HEAD.
            for slot in 0..6 {
                let item = look
                    .gear
                    .get(slot)
                    .filter(|text| !text.is_empty() && text.len() <= 8000)
                    .and_then(|text| {
                        let text = text.trim();
                        let (tag, used) = horizon_core::nbt::parse_snbt(text).ok()?;
                        if used != text.len() {
                            return None;
                        }
                        horizon_items::item_nbt::item_from_nbt_in(
                            &tag,
                            &game.res.items().component_defaults,
                        )
                    });
                if slot < 2 && picture.guard.is_some() {
                    picture.guard.as_mut().unwrap().held[slot] = item;
                } else if slot == 0 && picture.fishing.is_some() {
                    picture.fishing.as_mut().unwrap().held = item;
                } else if slot == 1 && picture.strike.is_some() {
                    picture.strike.as_mut().unwrap().held_off = item;
                } else {
                    picture.mob.extra.set_slot_stack(slot, item);
                }
            }
            // A gear-only update does not invalidate the observed player texture.
            picture.textures = look.textures.as_ref().map(|value| {
                let signature = if look.signature.is_some() {
                    horizon_client::skins::Signature::Signed
                } else {
                    horizon_client::skins::Signature::Unsigned
                };
                horizon_client::skins::unpack_known(value, signature)
            });
        }
        if changed {
            picture
                .motion
                .report(player.position, player.yaw, player.pitch, player.gliding);
        }
        // Retain a skin already observed after its live player leaves tracking range.
        if let Some(live) = game
            .mobs
            .iter()
            .find(|m| game.remote_player_name(m.id) == Some(player.name.as_str()))
        {
            picture.mob.extra.hidden_model_parts = live.extra.hidden_model_parts;
            if let Some(skin) = &live.skin {
                picture.mob.skin = Some(skin.clone());
                picture.mob.slim = live.slim;
                picture.mob.cape = live.cape.clone();
            }
        }
        pictures.insert(player.name, picture);
    }
    if offline {
        state.offline_players = pictures;
    } else {
        state.online_players = pictures;
    }
}

// Use the game's existing domain-checked skin downloader and atlas lifecycle.
fn resolve_skin(game: &mut Game<'_>, name: &str, player: &mut FarPlayer,
    saved: Option<&living_horizon::appearances::Appearance>) {
    // Match the live wearer even when this client has only seen the far model.
    // Only the high bit controls armor. Leave the seven skin-layer flags alone.
    if let Some((id, slim, hidden)) = game.remote.as_ref().and_then(|remote| {
        crate::game::remote::living_horizon_profiles::appearance(remote, name)
    }) {
        if let Some(hidden) = hidden {
            let parts = &mut player.mob.extra.hidden_model_parts;
            *parts = (*parts & 0x7f) | (u8::from(hidden) << 7);
        }
        if let Some(slim) = slim {
            let (skin, slim) = game.drawn_skin(id, (format!("skins/peer_{id:032x}"), slim));
            player.mob.skin = Some(skin);
            player.mob.slim = slim;
            return;
        }
    } else if let Some(saved) = saved {
        let parts = &mut player.mob.extra.hidden_model_parts;
        *parts = (*parts & 0x7f) | (u8::from(saved.hidden) << 7);
        if let Some(pixels) = &saved.pixels {
            if !game.gui.atlas.sprites.contains_key(&saved.location) {
                game.store_skin(saved.location.clone(), pixels.to_vec());
            }
            if player.mob.skin.as_ref() != Some(&saved.location) {
                player.mob.skin = Some(saved.location.clone());
            }
            player.mob.slim = saved.slim;
            return;
        }
    } else if player.remembered && player.mob.skin.as_deref().is_some_and(|s| s.starts_with("skins/peer_")) {
        return;
    }
    // Returning to the profile skin must also clear the previous custom image.
    if player.mob.skin.as_deref().is_some_and(|s| s.starts_with("skins/peer_")) {
        player.mob.skin = None;
        player.mob.slim = false;
    }
    let Some(textures) = player.textures.as_ref() else {
        return;
    };
    let skin = {
        let mut downloads = game.skin_downloads.borrow_mut();
        horizon_client::skins::lookup(textures, true, |kind, url| downloads.state(kind, url))
    };
    let Some(Some(skin)) = skin else { return };
    let uuid = horizon_protocol::crypto::offline_uuid(name);
    let (ready, slim) = game.drawn_skin(uuid, (skin.clone(), textures.slim));
    if ready == skin {
        player.mob.skin = Some(ready);
        player.mob.slim = slim;
    }
    if let Some(cape) = horizon_client::skins::cape(textures) {
        if game.gui.atlas.sprites.contains_key(&cape) {
            game.skin_downloads.borrow_mut().drawn(&cape);
            player.mob.cape = Some(cape);
        } else {
            game.skin_downloads.borrow_mut().again(&cape);
        }
    } else {
        player.mob.cape = None;
    }
}

/// A loaded collision surface for a perched bird.
fn pigeon_perch(game:&Game<'_>,x:i32,z:i32,view_y:i32)->Option<f64> {
    if !game.world.is_loaded_at(x,view_y,z) { return None; }
    let top=game.rain_height(x,z); let y=top.checked_sub(1)?;
    if !game.world.is_loaded_at(x,y,z) || !game.world.is_loaded_at(x,top,z) { return None; }
    let facts=game.res.facts().get(game.world.block(x,y,z));
    if facts.fluid!=horizon_items::blocks::Fluid::None { return None; }
    let bounds=game.block_collision_shape([x,y,z]).bounds()?;
    let height=f64::from(y)+bounds.max_position().y;
    if !height.is_finite() { return None; }
    Some(height)
}
/// A coastal loaded column, including both water and dry shore.
fn gull_coast(game:&Game<'_>,x:i32,z:i32,view_y:i32)->Option<f64> {
    if !game.world.is_loaded_at(x,view_y,z) {return None;}
    let top=game.rain_height(x,z);let y=top.checked_sub(1)?;
    if !game.world.is_loaded_at(x,y,z) {return None;}
    let chunk=game.world.chunks.get(&(x >> 4,z >> 4))?;
    let biome=&game.res.biomes().get(chunk.biome(x,top,z)).name;
    if !["beach","ocean","shore"].iter().any(|part|biome.contains(part)) {return None;}
    let facts=game.res.facts().get(game.world.block(x,y,z));
    if facts.fluid==horizon_items::blocks::Fluid::Water {Some(f64::from(top))} else {pigeon_perch(game,x,z,view_y)}
}
/// The highest non-air block of a loaded column, including crops and leaves.
fn percher_top(game:&Game<'_>,x:i32,z:i32,view_y:i32)->Option<i32> {
    if !game.world.is_loaded_at(x,view_y,z) {return None;}
    let chunk=game.world.chunks.get(&(x >> 4,z >> 4))?;
    chunk.highest(game.world.air.0,|y| !game.res.facts().is_air(game.world.block(x,y,z))).and_then(|y|y.checked_add(1))
}
/// The original distinguishes farmland, leaves and non-coastal water.
fn percher_habitat(game:&Game<'_>,x:i32,z:i32,view_y:i32)->Option<(living_horizon::perchers::Kind,f64)> {
    use living_horizon::perchers::Kind;
    let top=percher_top(game,x,z,view_y)?;let y=top.checked_sub(1)?;
    if !game.world.is_loaded_at(x,y,z) {return None;}
    let facts=game.res.facts().get(game.world.block(x,y,z));let name=facts.name.as_ref();
    let kind=if name=="minecraft:farmland" || game.res.items().block_in_tag("minecraft:crops",name) {Kind::Robin}
        else if game.res.items().block_in_tag("minecraft:leaves",name) {Kind::Tit}
        else if facts.fluid==horizon_items::blocks::Fluid::Water {
            let chunk=game.world.chunks.get(&(x >> 4,z >> 4))?;let biome=&game.res.biomes().get(chunk.biome(x,top,z)).name;
            if ["beach","ocean","shore"].iter().any(|part|biome.contains(part)) {return None;} Kind::Duck
        } else {return None;};
    percher_surface(game,kind,x,z,view_y).map(|height|(kind,height))
}
fn percher_surface(game:&Game<'_>,kind:living_horizon::perchers::Kind,x:i32,z:i32,view_y:i32)->Option<f64> {
    use living_horizon::perchers::Kind;
    let top=if kind==Kind::Robin {game.rain_height(x,z)} else {percher_top(game,x,z,view_y)?};
    let y=top.checked_sub(1)?;if !game.world.is_loaded_at(x,y,z) || !game.world.is_loaded_at(x,top,z) {return None;}
    let facts=game.res.facts().get(game.world.block(x,y,z));
    match kind {
      Kind::Duck => (facts.fluid==horizon_items::blocks::Fluid::Water).then_some(f64::from(top)),
      Kind::Tit => {if !game.res.items().block_in_tag("minecraft:leaves",facts.name.as_ref()) {return None;}let bounds=game.block_collision_shape([x,y,z]).bounds()?;Some(f64::from(y)+bounds.max_position().y)},
      Kind::Robin => {if facts.fluid!=horizon_items::blocks::Fluid::None || game.res.items().block_in_tag("minecraft:leaves",facts.name.as_ref()) {return None;}let bounds=game.block_collision_shape([x,y,z]).bounds()?;Some(f64::from(y)+bounds.max_position().y)},
    }
}
/// A non-natural surface at least five blocks above a loaded neighboring column.
fn pigeon_building(game:&Game<'_>,x:i32,z:i32,view_y:i32)->Option<f64> {
    let height=pigeon_perch(game,x,z,view_y)?;let top=game.rain_height(x,z);let y=top.checked_sub(1)?;
    let facts=game.res.facts().get(game.world.block(x,y,z));let name=facts.name.as_ref();
    if ["minecraft:leaves","minecraft:logs","minecraft:dirt","minecraft:sand","minecraft:base_stone_overworld","minecraft:snow","minecraft:ice","minecraft:replaceable","minecraft:flowers"].iter().any(|tag|game.res.items().block_in_tag(tag,name))
        || matches!(name,"minecraft:gravel"|"minecraft:water"|"minecraft:grass_block") { return None; }
    let mut around=i32::MAX;for (dx,dz) in [(6,0),(-6,0),(0,6),(0,-6)] {
        let nx=x.checked_add(dx)?;let nz=z.checked_add(dz)?;if !game.world.is_loaded_at(nx,view_y,nz) {return None;}
        around=around.min(game.rain_height(nx,nz));
    }
    (top.saturating_sub(around)>=5).then_some(height)
}

fn safe_resting_step(game: &Game<'_>, mob: &Mob, next: [f64; 3]) -> bool {
    resting_collision(game,mob,next,true)
}
fn resting_collision(game: &Game<'_>, mob: &Mob, next: [f64;3], support: bool) -> bool {
    let (width, height, _) = mob.dims();
    volume_collision(game,next,width,height,support,false)
}
fn volume_collision(game: &Game<'_>, next:[f64;3], width:f64, height:f64, support:bool, allow_water:bool) -> bool {
    living_horizon::resting::safe_step(
        |at, check| {
            use living_horizon::resting::Check;
            if !game.world.is_loaded_at(at[0], at[1], at[2]) {
                return false;
            }
            let state = game.world.block(at[0], at[1], at[2]);
            let facts = game.res.facts().get(state);
            if facts.fluid != horizon_items::blocks::Fluid::None && !(allow_water && facts.fluid == horizon_items::blocks::Fluid::Water) {
                return false;
            }
            let shape = game.block_collision_shape(at);
            match check {
                Check::Body { min, max } => !shape.boxes().iter().any(|b| {
                    let a = b.min_position();
                    let z = b.max_position();
                    a.x < max[0]
                        && z.x > min[0]
                        && a.y < max[1]
                        && z.y > min[1]
                        && a.z < max[2]
                        && z.z > min[2]
                }),
                Check::Support { x, z, top } => {
                    !support || (!facts.classes.iter().any(|c| c.ends_with("LeavesBlock"))
                        && shape.boxes().iter().any(|b| {
                            let a = b.min_position();
                            let m = b.max_position();
                            x >= a.x && x <= m.x && z >= a.z && z <= m.z && (m.y - top).abs() < 0.01
                        }))
                }
            }
        },
        next,
        width,
        height,
    )
}

/// A loaded water surface close to the saved hull, including partial fluid heights.
fn boat_surface(game: &Game<'_>, x:i32, z:i32, around:f64) -> Option<f64> {
    if !around.is_finite() { return None; }
    let y=around.floor() as i32;
    ((y.saturating_sub(2))..=y.saturating_add(1)).filter_map(|y| {
        if !game.world.is_loaded_at(x,y,z) || !game.world.is_loaded_at(x,y.saturating_add(1),z) { return None; }
        let (height,_)=game.fluid_height_of(x,y,z,Some(horizon_items::blocks::Fluid::Water))?;
        let surface=f64::from(y)+f64::from(height);
        ((surface-around).abs()<=1.5).then_some(surface)
    }).min_by(|a,b|(a-around).abs().total_cmp(&(b-around).abs()))
}
fn boat_water_plan(game:&Game<'_>,home:[f64;3], id:[i32;4]) -> Option<living_horizon::paths::Plan> {
    let (bx,bz)=(home[0].floor() as i32,home[2].floor() as i32);
    let surface=boat_surface(game,bx,bz,home[1])?;
    let draft=surface-home[1]; if !(0.0..=1.5).contains(&draft) { return None; }
    let mut heights=[f64::NAN;17*17];
    for i in 0..17 { for j in 0..17 {
        let x=bx+i as i32-8; let z=bz+j as i32-8;
        if let Some(y)=boat_surface(game,x,z,surface) { if (y-surface).abs()<=0.2 { heights[i*17+j]=y-draft; } }
    }}
    let seed=((id[0] as u32 as u64)<<32)|id[3] as u32 as u64;
    living_horizon::paths::Plan::choose(living_horizon::paths::Ground{origin:home,heights},0.9,seed)
}
fn boat_clear(game:&Game<'_>, p:[f64;3]) -> bool {
    for (dx,dz) in [(0.,0.),(-0.45,-0.45),(-0.45,0.45),(0.45,-0.45),(0.45,0.45)] {
        let x=(p[0]+dx).floor() as i32;let z=(p[2]+dz).floor() as i32;
        let Some(y)=boat_surface(game,x,z,p[1]) else { return false };
        if !(0.0..=1.5).contains(&(y-p[1])) { return false; }
    }
    volume_collision(game,p,0.9,0.6,false,true)
}

/// Highest safe support at or below an airborne figure, limited to loaded blocks.
fn resting_floor(game: &Game<'_>, mob: &Mob, position: [f64;3]) -> Option<f64> {
    let x=position[0].floor() as i32; let z=position[2].floor() as i32; let top=position[1].floor() as i32;
    for y in (top.saturating_sub(4)..=top).rev() {
        if !game.world.is_loaded_at(x,y,z) { return None; }
        let at=[x,y,z];
        if let Some(bounds)=game.block_collision_shape(at).bounds() {
            let height=f64::from(y)+bounds.max_position().y;
            if height <= position[1]+0.01 && safe_resting_step(game,mob,[position[0],height,position[2]]) { return Some(height); }
        }
    }
    None
}

fn shore_at(game: &Game<'_>, spot: [i32; 3], side: [i32; 2]) -> Option<[f64; 3]> {
    living_horizon::fishing::shore(spot, side, |at| {
        let above = [at[0], at[1].saturating_add(1), at[2]];
        game.world.is_loaded_at(at[0],at[1],at[2]) && game.world.is_loaded_at(above[0],above[1],above[2])
            && game.res.facts().get(game.world.block(at[0],at[1],at[2])).fluid == horizon_items::blocks::Fluid::Water
            && game.res.facts().is_air(game.world.block(above[0],above[1],above[2]))
    })
}

fn release_fishing(player: &mut FarPlayer) {
    if let Some(fish) = player.fishing.take() {
        if let Some(guard) = &mut player.guard { guard.held[0] = fish.held; }
        else { player.mob.extra.set_slot_stack(0, fish.held); }
    }
}

/// Match the source's body-column fire check and eye-level fluid height.
fn environment_swirl(game: &Game<'_>, player: &FarPlayer) -> Option<living_horizon::environment::Swirl> {
    if player.reported_riding || player.resting.is_none() || !living_horizon::offline_life_enabled() { return None; }
    let p=player.motion.position; let viewer=game.player.as_ref()?;
    let dx=viewer.position.x-p[0]; let dz=viewer.position.z-p[2];
    if dx*dx+dz*dz >= 48.*48. { return None; }
    let x=p[0].floor() as i32; let z=p[2].floor() as i32;
    let height=player.mob.dims().1; let eye=p[1]+player.mob.dims().2;
    if !height.is_finite() || !(0.0..=16.0).contains(&height) || !eye.is_finite() { return None; }
    let mut fire=false;
    for y in (p[1].floor() as i32)..=((p[1]+height).floor() as i32) {
        if !game.world.is_loaded_at(x,y,z) { return None; }
        let state=game.world.block(x,y,z); let facts=game.res.facts().get(state);
        if facts.fluid == horizon_items::blocks::Fluid::Lava || game.res.items().block_in_tag("minecraft:fire",&facts.name)
            || facts.name.as_ref()=="minecraft:magma_block" || (facts.name.ends_with("campfire") && game.res.animate().is_lit_campfire(state.0)) { fire=true; break; }
    }
    let y=eye.floor() as i32;
    if !game.world.is_loaded_at(x,y,z) { return None; }
    let water=game.fluid_height_of(x,y,z,Some(horizon_items::blocks::Fluid::Water)).map(|(h,_)|h);
    living_horizon::environment::swirl(fire,eye,y,water)
}

/// Loaded ceiling underside with two air blocks below, as used by the source bat roosts.
fn bat_ceiling(game: &Game<'_>, x:f64, z:f64, near:f64) -> Option<[f64;3]> {
    if !x.is_finite() || !z.is_finite() || !near.is_finite() { return None; }
    let x=x.floor() as i32; let z=z.floor() as i32; let near=near.floor() as i32;
    if !game.world.is_loaded_at(x,near,z) { return None; }
    let top=game.rain_height(x,z).saturating_sub(2); let bottom=near.saturating_sub(15);
    if top<bottom { return None; }
    for y in (bottom..=top).rev() {
        if !game.world.is_loaded_at(x,y,z) || !game.world.is_loaded_at(x,y-1,z) || !game.world.is_loaded_at(x,y+1,z) { continue; }
        let at=game.world.block(x,y,z); let below=game.world.block(x,y-1,z); let above=game.world.block(x,y+1,z);
        if game.res.facts().is_air(at) && game.res.facts().is_air(below) && game.res.facts().get(above).sturdy_full & 1 != 0 {
            return Some([f64::from(x)+0.5,f64::from(y)+0.1,f64::from(z)+0.5]);
        }
    }
    None
}

/// A solid roof or leaves within the source's 20-block shelter range.
fn covered(game: &Game<'_>, at: [i32; 3]) -> bool {
    for up in 2..=20 {
        let y = at[1].saturating_add(up);
        if !game.world.is_loaded_at(at[0], y, at[2]) { return false; }
        if game.block_collision_shape([at[0], y, at[2]]).bounds().is_some() { return true; }
    }
    false
}

/// A visible and unoccupied bed head in loaded terrain.
fn available_bed(game: &Game<'_>, head: [i32; 3]) -> Option<(i32, f64)> {
    if !game.world.is_loaded_at(head[0], head[1], head[2]) {
        return None;
    }
    let state = game.world.block(head[0], head[1], head[2]);
    let facts = game.res.facts().get(state);
    if !facts.name.ends_with("_bed") {
        return None;
    }
    let props = &game.pack.assets.registry.state(state)?.properties;
    if props.get("part").map(String::as_str) != Some("head")
        || props.get("occupied").map(String::as_str) == Some("true")
    {
        return None;
    }
    if game.mobs.iter().any(|m| {
        m.extra.ints[1] != 0
            && m.position.x.floor() as i32 == head[0]
            && m.position.y.floor() as i32 == head[1]
            && m.position.z.floor() as i32 == head[2]
    }) {
        return None;
    }
    let facing =
        horizon_client::mobs::villager::bed_facing_code(props.get("facing").map(String::as_str));
    let top = game.block_collision_shape(head).bounds()?.max_position().y;
    Some((facing, top))
}

fn within_roam(p: [f64; 3], anchor: [f64; 3]) -> bool {
    (p[0] - anchor[0]).hypot(p[2] - anchor[2]) <= f64::from(living_horizon::offline_roam())
}

fn find_bed(
    game: &Game<'_>,
    mob: &Mob,
    anchor: [f64; 3],
    claimed: &HashSet<[i32; 3]>,
) -> Option<living_horizon::resting::BedJourney> {
    let ground = sample_ground(game, mob, true)?;
    let [x, y, z] = [
        mob.position.x.floor() as i32,
        mob.position.y.floor() as i32,
        mob.position.z.floor() as i32,
    ];
    let mut candidates = Vec::new();
    for dx in -8i32..=8 {
        for dz in -8i32..=8 {
            for dy in -4i32..=4 {
                let head = [x + dx, y + dy, z + dz];
                if claimed.contains(&head) {
                    continue;
                }
                if let Some((facing, _)) = available_bed(game, head) {
                    candidates.push((dx * dx + dy * dy + dz * dz, head, facing));
                }
            }
        }
    }
    candidates.sort_unstable();
    for (_, head, facing) in candidates {
        if let Some(route) = ground.route_adjacent(
            [mob.position.x, mob.position.y, mob.position.z],
            head,
            mob.dims().0,
        ) {
            if !route.iter().all(|p| within_roam(*p, anchor)) {
                continue;
            }
            return Some(living_horizon::resting::BedJourney {
                head,
                facing,
                route,
                cursor: 0,
                sleeping: false,
            });
        }
    }
    None
}

fn find_visit(
    game: &Game<'_>,
    mob: &Mob,
    anchor: [f64; 3],
    seed: u64,
) -> Option<living_horizon::resting::Visit> {
    let ground = sample_ground(game, mob, true)?;
    let [x, y, z] = [
        mob.position.x.floor() as i32,
        mob.position.y.floor() as i32,
        mob.position.z.floor() as i32,
    ];
    let mut sights = Vec::new();
    for dx in -8i32..=8 {
        for dz in -8i32..=8 {
            for dy in -4i32..=4 {
                let at = [x + dx, y + dy, z + dz];
                if !game.world.is_loaded_at(at[0], at[1], at[2]) {
                    continue;
                }
                let block = &game
                    .res
                    .facts()
                    .get(game.world.block(at[0], at[1], at[2]))
                    .name;
                if living_horizon::resting::interesting(block) {
                    sights.push((at, block.to_string()));
                }
            }
        }
    }
    if sights.is_empty() {
        return None;
    }
    let offset = seed as usize % sights.len();
    for i in 0..sights.len() {
        let (target, block) = &sights[(i + offset) % sights.len()];
        if let Some(route) = ground.route_adjacent(
            [mob.position.x, mob.position.y, mob.position.z],
            *target,
            mob.dims().0,
        ) {
            if !route.iter().all(|p| within_roam(*p, anchor)) {
                continue;
            }
            return Some(living_horizon::resting::Visit {
                target: *target,
                block: block.clone(),
                route,
                cursor: 0,
                until: 0,
            });
        }
    }
    None
}

/// Select the nearest drawn offline figure in the unobstructed six-block glance ray.
fn gaze_target(game: &Game<'_>, state: &State) -> Option<(String, [f64; 3])> {
    if game.spectator() || !living_horizon::offline_players_enabled() || !living_horizon::offline_life_enabled() { return None; }
    let (eye, direction) = game.aim()?;
    let wall = game.clip_ray(eye, direction, 6.0).map(|hit|
        (0..3).map(|i| (hit.point[i] - eye[i]).powi(2)).sum::<f64>().sqrt()
    ).unwrap_or(6.000001);
    let active = state.last_player_news.is_some_and(|last| state.tick.saturating_sub(last) < 60);
    let selected = selected_players(game, state, glam::DVec3::from_array(eye), active);
    let mut best: Option<(f64, &FarPlayer)> = None;
    for &p in &selected {
        if p.resting.is_none() { continue; }
        let pose = if p.mob.extra.ints[1] != 0 { living_horizon::aim::Pose::Sleeping }
            else if p.mob.extra.passenger && !p.reported_riding { living_horizon::aim::Pose::Sitting }
            else { living_horizon::aim::Pose::Standing };
        let v = p.mob.position;
        if let Some(distance) = living_horizon::aim::gaze(eye, direction, [v.x,v.y,v.z], pose, wall) {
            if best.is_none_or(|(old,_)| distance < old) { best = Some((distance,p)); }
        }
    }
    let (_, chosen) = best?;
    let name = state.offline_players.iter().find(|(_,p)| std::ptr::eq(*p,chosen))?.0.clone();
    Some((name, eye))
}

fn respond_to_gaze(game: &Game<'_>, p: &mut FarPlayer, eye: [f64;3], watched: bool) {
    p.mob.extra.crouching = false;
    if p.guard.is_some() || p.strike.is_some() || p.flight.is_some() || p.mob.extra.ints[1] != 0 { return; }
    let v = p.mob.position;
    let dx = eye[0]-v.x; let dz = eye[2]-v.z;
    let target = (-dx).atan2(dz).to_degrees() as f32;
    let moving = (p.motion.position[0]-p.motion.previous[0]).hypot(p.motion.position[2]-p.motion.previous[2]) > 0.02;
    let standing = !moving && !p.mob.extra.passenger && !p.reported_riding;
    if standing {
        p.mob.body_yaw = living_horizon::motion::approach_degrees(p.mob.previous_body_yaw, target);
    }
    let relative = (target - p.mob.body_yaw + 180.).rem_euclid(360.) - 180.;
    let head_target = p.mob.body_yaw + relative.clamp(-75.,75.);
    p.mob.head_yaw = living_horizon::motion::approach_degrees(p.mob.previous_head_yaw, head_target);
    let pitch = (-(eye[1] - (v.y + 1.62))).atan2(dx.hypot(dz)).to_degrees() as f32;
    p.mob.head_pitch = p.mob.previous_head_pitch + (pitch - p.mob.previous_head_pitch).clamp(-10.,10.);
    p.mob.extra.crouching = watched && standing && relative.abs() < 30. && game.player.as_ref().is_some_and(|viewer| viewer.local_crouching);
}

/// A click on a drawn player is visual only; the normal game attack still proceeds.
pub(super) fn click(game: &Game<'_>) {
    if game.screen != crate::game::Screen::Playing || game.dialog_open() { return; }
    STATE.with(|state| {
        if let Some(state) = state.borrow_mut().as_mut() { observe_strike(game, state); }
    });
}

fn observe_strike(game: &Game<'_>, state: &mut State) {
    if !living_horizon::offline_players_enabled()
        || !living_horizon::offline_life_enabled()
    {
        return;
    }
    let Some((eye, direction)) = game.aim() else {
        return;
    };
    let wall = game
        .clip_ray(eye, direction, 3.0)
        .map(|hit| {
            (0..3)
                .map(|i| (hit.point[i] - eye[i]).powi(2))
                .sum::<f64>()
                .sqrt()
        })
        .unwrap_or(3.000001);
    let camera = glam::DVec3::from_array(eye);
    let active = state
        .last_player_news
        .is_some_and(|last| state.tick.saturating_sub(last) < 60);
    let selected = selected_players(game, state, camera, active);
    let mut best: Option<(f64, &FarPlayer)> = None;
    for &player in &selected {
        if player.resting.is_none() {
            continue;
        }
        let pose = if player.mob.extra.ints[1] != 0 {
            living_horizon::aim::Pose::Sleeping
        } else if player.mob.extra.passenger && !player.reported_riding {
            living_horizon::aim::Pose::Sitting
        } else {
            living_horizon::aim::Pose::Standing
        };
        let p = player.mob.position;
        if let Some(distance) =
            living_horizon::aim::hit(eye, direction, [p.x, p.y, p.z], pose, 3.0, wall)
        {
            if best.is_none_or(|(old, _)| distance < old) {
                best = Some((distance, player));
            }
        }
    }
    let Some((_, chosen)) = best else {
        return;
    };
    let Some(name) = state
        .offline_players
        .iter()
        .find(|(_, player)| std::ptr::eq(*player, chosen))
        .map(|(name, _)| name.clone())
    else {
        return;
    };
    let Some(player) = state.offline_players.get_mut(&name) else {
        return;
    };
    if player.guard.is_some() {
        return;
    }
    if let Some(strike) = &mut player.strike {
        strike.until = state.tick.saturating_add(30);
        strike.from = eye;
    } else {
        let held_off = player.mob.extra.slot_stack(1).cloned();
        player.strike = Some(Strike {
            until: state.tick.saturating_add(30),
            from: eye,
            held_off,
        });
        player.mob.extra.set_slot_stack(
            1,
            Some(horizon_items::items::ItemStack::new("minecraft:shield", 1)),
        );
        player.mob.extra.using_item = 72000;
        player.mob.extra.using_off_hand = true;
    }
}

fn release_strike(mob: &mut Mob, strike: &mut Option<Strike>) {
    if let Some(strike) = strike.take() {
        mob.extra.set_slot_stack(1, strike.held_off);
        mob.extra.using_item = 0;
        mob.extra.using_off_hand = false;
    }
}

fn release_guard(mob: &mut Mob, guard: &mut Option<Guard>) {
    if let Some(guard) = guard.take() {
        let [main, off] = guard.held;
        mob.extra.set_slot_stack(0, main);
        mob.extra.set_slot_stack(1, off);
        mob.extra.using_item = 0;
        mob.extra.using_off_hand = false;
    }
}

fn tick_guard(
    game: &Game<'_>,
    _name: &str,
    mob: &mut Mob,
    motion: &mut living_horizon::player_motion::Motion,
    guard: &mut Option<Guard>,
    strike: &mut Option<Strike>,
    tick: u64,
    scan: bool,
    anchor: [f64; 3],
    budget: &mut usize,
) -> bool {
    let position = motion.position;
    let near = game.player.as_ref().is_some_and(|p| {
        let dx = p.position.x - position[0];
        let dz = p.position.z - position[2];
        dx * dx + dz * dz
            < if guard.is_some() {
                64. * 64.
            } else {
                48. * 48.
            }
    });
    if !near {
        release_guard(mob, guard);
        return false;
    }
    if scan {
        let eye =
            horizon_core::geometry::Vec3::new(position[0], position[1] + mob.dims().2, position[2]);
        let world = game.mob_world_base(&[]);
        let threat = game
            .mobs
            .iter()
            .filter(|other| other.is_enemy() && other.health > 0.)
            .filter_map(|other| {
                let p = other.position;
                let d = (p.x - position[0]).powi(2)
                    + (p.y - position[1]).powi(2)
                    + (p.z - position[2]).powi(2);
                (d < 100.
                    && world.line_of_sight(
                        eye,
                        horizon_core::geometry::Vec3::new(p.x, p.y + other.dims().2, p.z),
                    ))
                .then_some((d, [p.x, p.y, p.z]))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, p)| p);
        if threat.is_some() && guard.is_none() {
            let offhand = strike
                .take()
                .map(|strike| strike.held_off)
                .unwrap_or_else(|| mob.extra.slot_stack(1).cloned());
            *guard = Some(Guard {
                state: Default::default(),
                held: [mob.extra.slot_stack(0).cloned(), offhand],
                retreat: Vec::new(),
                cursor: 0,
                retry: 0,
            });
            mob.extra.set_slot_stack(
                0,
                Some(horizon_items::items::ItemStack::new(
                    "minecraft:iron_sword",
                    1,
                )),
            );
            mob.extra.set_slot_stack(
                1,
                Some(horizon_items::items::ItemStack::new("minecraft:shield", 1)),
            );
            mob.extra.using_item = 72000;
            mob.extra.using_off_hand = true;
        }
        if let Some(guard) = guard.as_mut() {
            guard.state.scan(tick, threat);
        }
    }
    let Some(active) = guard.as_mut() else {
        return false;
    };
    if !active.state.active(tick) {
        release_guard(mob, guard);
        return false;
    }
    mob.extra.passenger = false;
    if let Some(threat) = active.state.target {
        let dx = threat[0] - position[0];
        let dz = threat[2] - position[2];
        let yaw = (-dx).atan2(dz).to_degrees() as f32;
        if active.retreat.is_empty() && dx.hypot(dz) < 3.5 && tick >= active.retry && *budget > 0 {
            *budget -= 1;
            let mut here = mob.clone();
            here.position =
                horizon_core::geometry::Vec3::new(position[0], position[1], position[2]);
            active.retreat = sample_ground(game, &here, true)
                .and_then(|ground| {
                    ground.retreat_route(
                        position,
                        threat,
                        mob.dims().0,
                        anchor,
                        f64::from(living_horizon::offline_roam()),
                    )
                })
                .unwrap_or_default();
            active.cursor = 0;
            active.retry = tick.saturating_add(20);
        }
        while active.cursor < active.retreat.len() {
            let target = active.retreat[active.cursor];
            let sx = target[0] - position[0];
            let sz = target[2] - position[2];
            let distance = sx.hypot(sz);
            if distance < 0.02 {
                active.cursor += 1;
                continue;
            }
            let amount = distance.min(0.2);
            let next = [
                position[0] + sx / distance * amount,
                target[1],
                position[2] + sz / distance * amount,
            ];
            if within_roam(next, anchor) && safe_resting_step(game, mob, next) {
                motion.local_step(next, yaw);
            } else {
                active.retreat.clear();
                active.cursor = 0;
                active.retry = tick.saturating_add(20);
                motion.local_step(position, yaw);
            }
            return true;
        }
        active.retreat.clear();
        active.cursor = 0;
        motion.local_step(position, yaw);
    } else {
        active.retreat.clear();
        active.cursor = 0;
        motion.local_step(position, motion.head_yaw);
    }
    true
}

fn tick_resting(
    game: &Game<'_>,
    name: &str,
    player: &mut FarPlayer,
    tick: u64,
    guard_scan: bool,
    blast: Option<[f64;3]>,
    budget: &mut usize,
    claimed: &mut HashSet<[i32; 3]>,
    warm_claimed: &mut HashSet<[i32; 3]>,
    fish_claimed: &mut Vec<[i32; 3]>,
    fish_effects: &mut Vec<FishEffect>,
    mut chat: Option<&mut living_horizon::chat::Pair>,
    chat_positions: &HashMap<String,[f64;3]>,
    survey_queue: &mut living_horizon::survey::Queue,
    survey_job: &mut Option<LongSurvey>,
) {
    let Some(resting) = &mut player.resting else { return; };
    let enabled = living_horizon::offline_life_enabled();
    let anchor = resting.anchor;
    let mut current = player.motion.position;
    let loaded = game.world.is_loaded_at(
        anchor[0].floor() as i32,
        anchor[1].floor() as i32,
        anchor[2].floor() as i32,
    ) && game.world.is_loaded_at(
        current[0].floor() as i32,
        current[1].floor() as i32,
        current[2].floor() as i32,
    );
    let night = (12542..=23459).contains(&game.world.day_time.rem_euclid(24000));
    let evening = living_horizon::resting::evening(game.world.day_time, night);
    let raining = game.weather_levels(1.0).0 > 0.2 && game.can_have_weather();
    let sheltering = raining && living_horizon::resting::shelters(name);
    let wet = sheltering && game.raining_at(crate::game::BlockPos::new(current[0].floor() as i32, (current[1] + 1.62).floor() as i32, current[2].floor() as i32));
    if !enabled || !loaded || player.reported_riding || !sheltering { resting.shelter = None; }
    if sheltering && wet { resting.visit = None; }
    if !enabled || !loaded || player.reported_riding || night || sheltering {
        if let Some(fish) = player.fishing.take() {
            fish_claimed.retain(|spot| *spot != fish.spot);
            if let Some(guard) = &mut player.guard { guard.held[0] = fish.held; } else { player.mob.extra.set_slot_stack(0, fish.held); }
        }
        resting.fish_request = false;
        if let Some(warm) = resting.warm.take() { warm_claimed.remove(&warm.spot); }
        resting.warm_request = false;
    }
    let valid_bed = resting
        .bed
        .as_ref()
        .is_some_and(|bed| available_bed(game, bed.head).is_some());
    if !enabled || !loaded || player.reported_riding || !night || !valid_bed {
        if let Some(bed) = resting.bed.take() {
            claimed.remove(&bed.head);
            if bed.sleeping {
                if let Some(&stand) = bed.route.last() {
                    if safe_resting_step(game, &player.mob, stand) {
                        player.motion.snap(stand);
                        current = stand;
                    }
                }
            }
        }
        player.mob.extra.ints[1] = 0;
    }
    if !enabled || !loaded || player.reported_riding || night {
        resting.visit = None;
    }
    if !enabled || !loaded || player.reported_riding {
        player.flight = None;
        release_guard(&mut player.mob, &mut player.guard);
        if !enabled || !loaded {
            release_strike(&mut player.mob, &mut player.strike);
        }
    }
    if !enabled && !player.reported_riding {
        resting.forget_plan();
        player.motion.snap(anchor);
        player.mob.extra.passenger = true;
        return;
    }
    player.mob.extra.passenger = player.reported_riding;
    if player.reported_riding && enabled && loaded {
        if let Some(strike) = &player.strike {
            if tick < strike.until {
                let yaw = (-(strike.from[0] - current[0]))
                    .atan2(strike.from[2] - current[2])
                    .to_degrees() as f32;
                player.motion.local_step(current, yaw);
                return;
            }
        }
        release_strike(&mut player.mob, &mut player.strike);
        if let Some(mount) = &mut player.mount {
            if matches!(mount.kind,MountKind::Boat(_)) {
                let life=player.mount_life.get_or_insert_with(|| {
                    let home=living_horizon::boats::mount_position(anchor,mount.seat,mount.yaw);
                    living_horizon::mounted::GroundMount::new(home,mount.yaw)
                });
                if life.needs_plan(tick) && *budget>0 {
                    *budget-=1;let id=uuid_words(horizon_protocol::crypto::offline_uuid(name));
                    life.set_plan(boat_water_plan(game,life.home(),id),tick);
                }
                let (w,h,_)=player.mob.dims();
                if let Some(step)=life.step(current,mount.seat,tick,f64::from(living_horizon::offline_roam()),
                    |p|boat_clear(game,p),|p|volume_collision(game,p,w,h,false,true)) {
                    mount.yaw=step.yaw;player.motion.local_step(step.rider,step.yaw+mount.rider_yaw);
                } else { player.motion.local_step(current,player.motion.head_yaw); }
                return;
            }
            if let MountKind::Mob(template) = &mount.kind {
                if template.no_gravity || template.kind.id == "minecraft:happy_ghast" {
                    let id=uuid_words(horizon_protocol::crypto::offline_uuid(name));
                    let seed=((id[0] as u32 as u64)<<32)|id[3] as u32 as u64;
                    let life=player.air_life.get_or_insert_with(|| {
                        let home=living_horizon::boats::mount_position(anchor,mount.seat,mount.yaw);
                        living_horizon::mounted::AirMount::new(home,mount.yaw,seed,tick)
                    });
                    let allowed=life.needs_target(tick) && *budget>0;
                    if allowed { *budget-=1; }
                    let (mw,mh,_)=template.dims(); let (rw,rh,_)=player.mob.dims();
                    if let Some(step)=life.step(current,mount.seat,tick,f64::from(living_horizon::offline_roam()),allowed,
                        |m,r|volume_collision(game,m,mw,mh,false,false) && volume_collision(game,r,rw,rh,false,false)) {
                        mount.yaw=step.yaw;player.motion.local_step(step.rider,step.yaw+mount.rider_yaw);
                    } else {player.motion.local_step(current,player.motion.head_yaw);}
                    return;
                }
                let water = matches!(template.kind.category.as_str(), "water_creature" | "water_ambient" | "underground_water_creature" | "axolotls");
                if !water && !template.no_gravity && template.kind.id != "minecraft:happy_ghast" {
                    let life = player.mount_life.get_or_insert_with(|| {
                        let home = living_horizon::boats::mount_position(anchor,mount.seat,mount.yaw);
                        living_horizon::mounted::GroundMount::new(home,mount.yaw)
                    });
                    if life.needs_plan(tick) && *budget > 0 {
                        *budget -= 1;
                        let home=life.home(); let mut at_home=template.clone();
                        at_home.position=horizon_core::geometry::Vec3::new(home[0],home[1],home[2]);
                        let id=uuid_words(horizon_protocol::crypto::offline_uuid(name));
                        life.set_plan(ground_plan(game,&at_home,id,true),tick);
                    }
                    if let Some(step)=life.step(current,mount.seat,tick,f64::from(living_horizon::offline_roam()),
                        |p| resting_collision(game,template,p,true), |p| resting_collision(game,&player.mob,p,false)) {
                        mount.yaw=step.yaw;
                        player.motion.local_step(step.rider,step.yaw+mount.rider_yaw);
                    } else { player.motion.local_step(current,player.motion.head_yaw); }
                    return;
                }
            }
        }
        player.mount_life=None; player.air_life=None;
    }
    if !enabled || !loaded || player.reported_riding {
        resting.forget_plan();
        player
            .motion
            .report(current, player.motion.head_yaw, 0., false);
        return;
    }
    if let Some(blast)=blast {
        if let Some(bed)=resting.bed.take() {
            claimed.remove(&bed.head);
            if bed.sleeping { if let Some(&stand)=bed.route.last() { if safe_resting_step(game,&player.mob,stand) { player.motion.snap(stand); current=stand; } } }
        }
        player.mob.extra.ints[1]=0; player.mob.extra.passenger=false;
        resting.visit=None; resting.shelter=None; resting.warm_request=false; resting.fish_request=false;
        if let Some(warm)=resting.warm.take() { warm_claimed.remove(&warm.spot); }
        if let Some(fish)=player.fishing.take() { fish_claimed.retain(|p| *p!=fish.spot); if let Some(g)=&mut player.guard { g.held[0]=fish.held; } else { player.mob.extra.set_slot_stack(0,fish.held); } }
        release_strike(&mut player.mob,&mut player.strike);
        if let Some(pair)=chat.as_deref_mut() { pair.failed=true; }
        if player.guard.is_none() {
            player.guard=Some(Guard { state:Default::default(), held:[player.mob.extra.slot_stack(0).cloned(),player.mob.extra.slot_stack(1).cloned()],retreat:Vec::new(),cursor:0,retry:0 });
            player.mob.extra.set_slot_stack(0,Some(horizon_items::items::ItemStack::new("minecraft:iron_sword",1)));
            player.mob.extra.set_slot_stack(1,Some(horizon_items::items::ItemStack::new("minecraft:shield",1)));
            player.mob.extra.using_item=72000; player.mob.extra.using_off_hand=true;
        }
        if let Some(guard)=&mut player.guard { guard.state.scan(tick,Some(blast)); }
        if let Some(flight)=living_horizon::blast::Flight::new(current,blast) { player.flight=Some(FlightState { flight,landed:false,route:Vec::new(),cursor:0,failed:false }); }
    }
    if let Some(f)=&mut player.flight {
        if let Some(guard)=&mut player.guard { guard.state.scan(tick,Some(f.flight.blast)); }
        if !f.landed {
            let landed=f.flight.tick(|p|resting_collision(game,&player.mob,p,false), |p|resting_floor(game,&player.mob,p));
            let pos=f.flight.position; let dx=f.flight.blast[0]-pos[0]; let dz=f.flight.blast[2]-pos[2];
            player.motion.local_step(pos,(-dx).atan2(dz).to_degrees() as f32);
            if landed { f.landed=true; survey_queue.request(name); }
            return;
        }
    }
    if player.flight.is_none() && tick_guard(
        game,
        name,
        &mut player.mob,
        &mut player.motion,
        &mut player.guard,
        &mut player.strike,
        tick,
        guard_scan,
        anchor,
        budget,
    ) {
        if let Some(bed) = resting.bed.take() {
            claimed.remove(&bed.head);
            if bed.sleeping {
                if let Some(&stand) = bed.route.last() {
                    if safe_resting_step(game, &player.mob, stand) {
                        player.motion.snap(stand);
                    }
                }
            }
        }
        player.mob.extra.ints[1] = 0;
        resting.visit = None;
        resting.shelter = None;
        if let Some(warm) = resting.warm.take() { warm_claimed.remove(&warm.spot); }
        resting.warm_request = false;
        if let Some(fish) = player.fishing.take() { fish_claimed.retain(|s| *s != fish.spot); if let Some(g) = &mut player.guard { g.held[0] = fish.held; } else { player.mob.extra.set_slot_stack(0, fish.held); } }
        resting.fish_request = false;
        return;
    }
    if let Some(strike) = &player.strike {
        if tick < strike.until {
            let from = strike.from;
            if let Some(bed) = resting.bed.take() {
                claimed.remove(&bed.head);
                if bed.sleeping {
                    if let Some(&stand) = bed.route.last() {
                        if safe_resting_step(game, &player.mob, stand) {
                            player.motion.snap(stand);
                            current = stand;
                        }
                    }
                }
            }
            player.mob.extra.ints[1] = 0;
            player.mob.extra.passenger = false;
            resting.visit = None;
            resting.shelter = None;
            if let Some(warm) = resting.warm.take() { warm_claimed.remove(&warm.spot); }
            resting.warm_request = false;
            if let Some(fish) = player.fishing.take() { fish_claimed.retain(|s| *s != fish.spot); player.mob.extra.set_slot_stack(0, fish.held); }
            resting.fish_request = false;
            let yaw = (-(from[0] - current[0]))
                .atan2(from[2] - current[2])
                .to_degrees() as f32;
            player.motion.local_step(current, yaw);
            return;
        }
    }
    release_strike(&mut player.mob, &mut player.strike);
    if player.flight.is_none() { if let Some(pair)=chat.as_deref_mut() {
        if pair.listener == name {
            if let Some(other)=chat_positions.get(&pair.caller) {
                let dx=other[0]-current[0]; let dz=other[2]-current[2]; player.mob.extra.passenger=false;
                player.motion.local_step(current,(-dx).atan2(dz).to_degrees() as f32);
            } else { pair.failed=true; }
            return;
        }
    } }
    let chat_target=if player.flight.is_some() { None } else { chat.as_ref().and_then(|pair| chat_positions.get(&pair.listener)).map(|p| [p[0].floor() as i32,p[1].floor() as i32,p[2].floor() as i32]) };
    let return_target=player.flight.as_ref().filter(|f| f.landed).map(|f| [f.flight.home[0].floor() as i32,f.flight.home[1].floor() as i32,f.flight.home[2].floor() as i32]);
    // One active survey shares a fixed column budget across every offline player.
    if survey_queue.next() == Some(name) {
        let invalid = survey_job.as_ref().is_some_and(|job| {
            job.owner != name
                || job.anchor != anchor
                || job.night != night
                || job.chat_target != chat_target
                || job.return_target != return_target
                || job.seeking_cover != sheltering
                || job.seeking_warm != (resting.warm_request && evening && !sheltering)
                || job.seeking_fish != (resting.fish_request && !night && !sheltering && !resting.warm_request)
                || job.radius != living_horizon::offline_roam()
        }) || resting.bed.is_some()
            || resting.visit.is_some()
            || resting.shelter.is_some()
            || resting.warm.is_some()
            || player.fishing.is_some();
        if invalid {
            *survey_job = None;
            survey_queue.finish(name);
        } else {
            if survey_job.is_none() {
                *survey_job = Some(LongSurvey {
                    owner: name.to_owned(),
                    anchor,
                    night,
                    radius: living_horizon::offline_roam(),
                    ground: living_horizon::survey::Survey::new(
                        [anchor[0].floor() as i32, anchor[2].floor() as i32],
                        living_horizon::offline_roam(),
                    ),
                    targets: Vec::new(),
                    covers: Vec::new(),
                    seeking_cover: sheltering,
                    seeking_warm: resting.warm_request && evening && !sheltering,
                    hearths: Vec::new(),
                    seeking_fish: resting.fish_request && !night && !sheltering && !resting.warm_request,
                    shores: Vec::new(),
                    chat_target,
                    chat_spots: Vec::new(),
                    return_target,
                });
            }
            if let Some(job) = survey_job.as_mut() {
                let by = anchor[1].floor() as i32;
                let done = job.ground.advance(96, |x, z| {
                    let height = sample_loaded_column(game, x, z, anchor[1], 2);
                    if job.seeking_cover && job.covers.len() < 4096 {
                        if let Some(y) = height {
                            let at = [x, y.floor() as i32, z];
                            if covered(game, at) { job.covers.push(at); }
                        }
                    }
                    if job.seeking_warm && job.hearths.len() < 4096 {
                        if let Some(y) = height {
                            let spot = [x, y.floor() as i32, z];
                            if !warm_claimed.contains(&spot) {
                                for [dx,dz] in [[1,0],[-1,0],[0,1],[0,-1]] {
                                    let at = [x+dx, spot[1], z+dz];
                                    if game.world.is_loaded_at(at[0],at[1],at[2]) && living_horizon::resting::hearth(&game.res.facts().get(game.world.block(at[0],at[1],at[2])).name) {
                                        job.hearths.push((spot,at)); break;
                                    }
                                }
                            }
                        }
                    }
                    if job.seeking_fish && job.shores.len() < 4096 {
                        if let Some(y) = height {
                            let spot = [x, y.floor() as i32, z];
                            if living_horizon::fishing::available(spot, fish_claimed) {
                                for side in [[1,0],[-1,0],[0,1],[0,-1]] {
                                    if let Some(water) = shore_at(game, spot, side) { job.shores.push((spot,side,water)); }
                                }
                            }
                        }
                    }
                    if let (Some(target),Some(y)) = (job.chat_target,height) {
                        let dx=f64::from(x-target[0]); let dz=f64::from(z-target[2]); let gap=dx.hypot(dz);
                        if (1.5..=2.6).contains(&gap) && (y-f64::from(target[1])).abs() <= 1.05 { job.chat_spots.push([x,y.floor() as i32,z]); }
                    }
                    if game.world.is_loaded_at(x, by, z) && job.targets.len() < 4096 {
                        for y in by.saturating_sub(4)..=by.saturating_add(6) {
                            let at = [x, y, z];
                            let matches = if night {
                                available_bed(game, at).is_some() && !claimed.contains(&at)
                            } else {
                                living_horizon::resting::interesting(
                                    &game.res.facts().get(game.world.block(x, y, z)).name,
                                )
                            };
                            if matches {
                                job.targets.push(at);
                            }
                        }
                    }
                    height
                });
                if done {
                    let targets: Vec<_> = job
                        .targets
                        .iter()
                        .copied()
                        .filter(|at| {
                            if night {
                                !claimed.contains(at) && available_bed(game, *at).is_some()
                            } else {
                                game.world.is_loaded_at(at[0], at[1], at[2])
                                    && living_horizon::resting::interesting(
                                        &game
                                            .res
                                            .facts()
                                            .get(game.world.block(at[0], at[1], at[2]))
                                            .name,
                                    )
                            }
                        })
                        .collect();
                    let normal = if job.return_target.is_none() && job.chat_target.is_none() && (night || (!job.seeking_cover && !job.seeking_warm && !job.seeking_fish)) { job.ground.route_to_any(current, &targets) } else { None };
                    if let Some((index, route)) = normal {
                        let target = targets[index];
                        if night {
                            if let Some((facing, _)) = available_bed(game, target) {
                                claimed.insert(target);
                                resting.bed = Some(living_horizon::resting::BedJourney {
                                    head: target,
                                    facing,
                                    route,
                                    cursor: 0,
                                    sleeping: false,
                                });
                            }
                        } else {
                            let block = game
                                .res
                                .facts()
                                .get(game.world.block(target[0], target[1], target[2]))
                                .name
                                .to_string();
                            resting.visit = Some(living_horizon::resting::Visit {
                                target,
                                block,
                                route,
                                cursor: 0,
                                until: 0,
                            });
                        }
                    }
                    if let Some(target)=job.return_target {
                        if let Some(f)=&mut player.flight {
                            if let Some((_,route))=job.ground.route_to_any_cell(current,&[target]) { f.route=route; f.cursor=0; }
                            else { f.failed=true; }
                        }
                    }
                    if job.return_target.is_none() && job.chat_target.is_some() {
                        if let Some(pair)=chat.as_deref_mut() {
                            if let Some((_,route))=job.ground.route_to_any_cell(current,&job.chat_spots) { pair.route=route; pair.cursor=0; }
                            else { pair.failed=true; }
                        }
                    }
                    if job.return_target.is_none() && job.chat_target.is_none() && job.seeking_fish && resting.bed.is_none() && resting.visit.is_none() {
                        let shores: Vec<_> = job.shores.iter().copied().filter(|(spot,side,_)| living_horizon::fishing::available(*spot, fish_claimed) && shore_at(game,*spot,*side).is_some()).collect();
                        let spots: Vec<_> = shores.iter().map(|(spot,_,_)| *spot).collect();
                        if let Some((index,route)) = job.ground.route_to_any_cell(current, &spots) {
                            let (spot, side, water) = shores[index]; fish_claimed.push(spot);
                            player.fishing = Some(Fishing { spot, side, water, route, cursor: 0, until: 0, bite: 0, cast: false, held: player.mob.extra.slot_stack(0).cloned() });
                        }
                        resting.fish_request = false;
                    }
                    if job.return_target.is_none() && job.chat_target.is_none() && job.seeking_warm && resting.bed.is_none() && resting.visit.is_none() {
                        let hearths: Vec<_> = job.hearths.iter().copied().filter(|(spot,at)| !warm_claimed.contains(spot) && game.world.is_loaded_at(at[0],at[1],at[2]) && living_horizon::resting::hearth(&game.res.facts().get(game.world.block(at[0],at[1],at[2])).name)).collect();
                        let spots: Vec<_> = hearths.iter().map(|(spot,_)| *spot).collect();
                        if let Some((index,route)) = job.ground.route_to_any_cell(current, &spots) {
                            let (spot, hearth) = hearths[index];
                            warm_claimed.insert(spot);
                            resting.warm = Some(living_horizon::resting::WarmJourney { hearth, spot, route, cursor: 0, until: 0 });
                        }
                        resting.warm_request = false;
                    }
                    if job.return_target.is_none() && job.chat_target.is_none() && job.seeking_cover && resting.bed.is_none() && resting.visit.is_none() {
                        let covers: Vec<_> = job.covers.iter().copied().filter(|at| covered(game, *at)).collect();
                        if let Some((index, route)) = job.ground.route_to_any_cell(current, &covers) {
                            resting.shelter = Some(living_horizon::resting::ShelterJourney { target: covers[index], route, cursor: 0 });
                        }
                        resting.shelter_retry = tick.saturating_add(200);
                    }
                    *survey_job = None;
                    survey_queue.finish(name);
                }
            }
        }
    }
    if let Some(f)=&mut player.flight {
        if f.failed { player.flight=None; return; }
        if f.route.is_empty() { survey_queue.request(name); player.motion.local_step(current,player.motion.head_yaw); return; }
        while f.cursor < f.route.len() {
            let target=f.route[f.cursor]; let dx=target[0]-current[0]; let dz=target[2]-current[2]; let dist=dx.hypot(dz);
            if dist<0.02 { f.cursor+=1; continue; }
            let amount=dist.min(0.11); let next=[current[0]+dx/dist*amount,target[1],current[2]+dz/dist*amount];
            if within_roam(next,anchor) && safe_resting_step(game,&player.mob,next) { player.motion.local_step(next,(-dx).atan2(dz).to_degrees() as f32); }
            else { f.failed=true; }
            return;
        }
        player.flight=None; return;
    }
    if let Some(pair)=chat.as_deref_mut() {
        let Some(other)=chat_positions.get(&pair.listener) else { pair.failed=true; return };
        player.mob.extra.passenger=false;
        if pair.arrived.is_none() {
            if pair.route.is_empty() { survey_queue.request(name); player.motion.local_step(current,player.motion.head_yaw); return; }
            while pair.cursor < pair.route.len() {
                let target=pair.route[pair.cursor]; let dx=target[0]-current[0]; let dz=target[2]-current[2]; let dist=dx.hypot(dz);
                if dist < 0.02 { pair.cursor+=1; continue; }
                let amount=dist.min(0.11); let next=[current[0]+dx/dist*amount,target[1],current[2]+dz/dist*amount];
                if within_roam(next,anchor) && safe_resting_step(game,&player.mob,next) { player.motion.local_step(next,(-dx).atan2(dz).to_degrees() as f32); }
                else { pair.failed=true; }
                return;
            }
            pair.arrived=Some(tick);
        }
        let dx=other[0]-current[0]; let dz=other[2]-current[2]; player.motion.local_step(current,(-dx).atan2(dz).to_degrees() as f32); return;
    }
    if night && resting.bed.is_none() && tick >= resting.bed_retry && *budget > 0 {
        *budget -= 1;
        let mut here = player.mob.clone();
        here.position = horizon_core::geometry::Vec3::new(current[0], current[1], current[2]);
        resting.bed = find_bed(game, &here, anchor, claimed);
        resting.bed_retry = tick.saturating_add(200);
        if let Some(bed) = &resting.bed {
            claimed.insert(bed.head);
        } else {
            survey_queue.request(name);
        }
    }
    if let Some(bed) = &mut resting.bed {
        player.mob.extra.passenger = false;
        let Some((facing, top)) = available_bed(game, bed.head) else {
            return;
        };
        if bed.sleeping {
            player.mob.extra.ints[1] = facing;
            return;
        }
        while bed.cursor < bed.route.len() {
            let target = bed.route[bed.cursor];
            let dx = target[0] - current[0];
            let dz = target[2] - current[2];
            let distance = dx.hypot(dz);
            if distance < 0.02 {
                bed.cursor += 1;
                continue;
            }
            let amount = distance.min(0.11);
            let next = [
                current[0] + dx / distance * amount,
                target[1],
                current[2] + dz / distance * amount,
            ];
            if within_roam(next, anchor) && safe_resting_step(game, &player.mob, next) {
                let yaw = (-dx).atan2(dz).to_degrees() as f32;
                player.motion.local_step(next, yaw);
            } else {
                claimed.remove(&bed.head);
                resting.bed = None;
                resting.bed_retry = tick.saturating_add(200);
            }
            return;
        }
        let stand = bed.route.last().copied();
        if stand.is_some_and(|p| safe_resting_step(game, &player.mob, p)) {
            let head = bed.head;
            let pos = [
                f64::from(head[0]) + 0.5,
                f64::from(head[1]) + top + 0.125,
                f64::from(head[2]) + 0.5,
            ];
            player.motion.snap(pos);
            player.mob.extra.ints[1] = facing;
            bed.facing = facing;
            bed.sleeping = true;
        }
        return;
    }
    if sheltering {
        if let Some(shelter) = &mut resting.shelter {
            if !covered(game, shelter.target) {
                resting.shelter = None;
            } else {
                player.mob.extra.passenger = false;
                while shelter.cursor < shelter.route.len() {
                    let target = shelter.route[shelter.cursor];
                    let dx = target[0]-current[0]; let dz = target[2]-current[2];
                    let distance = dx.hypot(dz);
                    if distance < 0.02 { shelter.cursor += 1; continue; }
                    let amount = distance.min(0.11);
                    let next = [current[0]+dx/distance*amount, target[1], current[2]+dz/distance*amount];
                    if within_roam(next, anchor) && safe_resting_step(game, &player.mob, next) {
                        player.motion.local_step(next, (-dx).atan2(dz).to_degrees() as f32);
                    } else { resting.shelter = None; }
                    return;
                }
                player.motion.local_step(current, player.motion.head_yaw);
                return;
            }
        }
        if !wet { player.motion.local_step(current, player.motion.head_yaw); return; }
        if tick >= resting.shelter_retry {
            resting.shelter_retry = tick.saturating_add(200);
            survey_queue.request(name);
        }
    }
    // With no reachable bed the original waits on its feet until the next search.
    if night {
        player.motion.local_step(current, player.motion.head_yaw);
        return;
    }
    let id = uuid_words(horizon_protocol::crypto::offline_uuid(name));
    let seed = ((id[0] as u32 as u64) << 32) | id[3] as u32 as u64;
    if let Some(fish) = &mut player.fishing {
        if shore_at(game,fish.spot,fish.side).is_none() {
            fish_claimed.retain(|s| *s != fish.spot);
            let held = fish.held.clone(); player.fishing = None; player.mob.extra.set_slot_stack(0,held);
        } else {
            player.mob.extra.passenger = false;
            while fish.cursor < fish.route.len() {
                let target = fish.route[fish.cursor]; let dx = target[0]-current[0]; let dz = target[2]-current[2]; let dist = dx.hypot(dz);
                if dist < 0.02 { fish.cursor += 1; continue; }
                let amount = dist.min(0.11); let next = [current[0]+dx/dist*amount,target[1],current[2]+dz/dist*amount];
                if within_roam(next,anchor) && safe_resting_step(game,&player.mob,next) { player.motion.local_step(next,(-dx).atan2(dz).to_degrees() as f32); }
                else { fish_claimed.retain(|s| *s != fish.spot); let held=fish.held.clone(); player.fishing=None; player.mob.extra.set_slot_stack(0,held); }
                return;
            }
            if fish.until == 0 { fish.until=tick.saturating_add(900+seed%900); fish.bite=10+(seed%30) as i32; player.mob.extra.set_slot_stack(0,Some(horizon_items::items::ItemStack::new("minecraft:fishing_rod",1))); }
            if tick >= fish.until { fish_claimed.retain(|s| *s != fish.spot); let held=fish.held.clone(); player.fishing=None; player.mob.extra.set_slot_stack(0,held); return; }
            fish.bite -= 1;
            let effects_near = game.player.as_ref().is_some_and(|viewer| {
                let dx=viewer.position.x-current[0]; let dz=viewer.position.z-current[2]; dx*dx+dz*dz < 48.*48.
            }) && fish_effects.len() < 128;
            if !fish.cast && fish.bite <= 0 {
                fish.cast=true; fish.bite=100+((seed^tick)%400) as i32;
                if effects_near { fish_effects.push(FishEffect::Splash(fish.water,6)); }
            } else if fish.cast && fish.bite <= -12 { fish.cast=false; fish.bite=30+((seed^tick)%60) as i32; }
            else if fish.cast && effects_near {
                if fish.bite == 0 { fish_effects.push(FishEffect::Splash(fish.water,10)); }
                else if let Some(at) = living_horizon::fishing::wake(fish.water,fish.bite,name) { fish_effects.push(FishEffect::Wake(at)); }
            }
            let dx=fish.water[0]-current[0]; let dz=fish.water[2]-current[2]; player.motion.local_step(current,(-dx).atan2(dz).to_degrees() as f32); return;
        }
    }
    if let Some(warm) = &mut resting.warm {
        let [x,y,z] = warm.hearth;
        if !game.world.is_loaded_at(x,y,z) || !living_horizon::resting::hearth(&game.res.facts().get(game.world.block(x,y,z)).name) {
            warm_claimed.remove(&warm.spot); resting.warm = None;
        } else {
            player.mob.extra.passenger = false;
            while warm.cursor < warm.route.len() {
                let target = warm.route[warm.cursor]; let dx = target[0]-current[0]; let dz = target[2]-current[2]; let dist = dx.hypot(dz);
                if dist < 0.02 { warm.cursor += 1; continue; }
                let amount = dist.min(0.11); let next = [current[0]+dx/dist*amount,target[1],current[2]+dz/dist*amount];
                if within_roam(next, anchor) && safe_resting_step(game, &player.mob, next) { player.motion.local_step(next, (-dx).atan2(dz).to_degrees() as f32); }
                else { warm_claimed.remove(&warm.spot); resting.warm = None; }
                return;
            }
            if warm.until == 0 { warm.until = tick.saturating_add(300 + seed % 300); }
            if tick >= warm.until { warm_claimed.remove(&warm.spot); resting.warm = None; return; }
            let dx = f64::from(x)+0.5-current[0]; let dz = f64::from(z)+0.5-current[2];
            player.motion.local_step(current,(-dx).atan2(dz).to_degrees() as f32); return;
        }
    }
    if evening && !sheltering && resting.visit.is_none() && !resting.warm_request && tick >= resting.warm_retry {
        resting.warm_retry = tick.saturating_add(160);
        let mut roll = seed ^ tick.wrapping_mul(0x9e3779b97f4a7c15);
        roll ^= roll >> 30; roll = roll.wrapping_mul(0xbf58476d1ce4e5b9); roll ^= roll >> 27; roll = roll.wrapping_mul(0x94d049bb133111eb); roll ^= roll >> 31;
        if roll % 100 < 60 { resting.warm_request = true; survey_queue.request(name); }
    }
    if !evening && !sheltering && resting.visit.is_none() && !resting.fish_request && tick >= resting.fish_retry {
        resting.fish_retry = tick.saturating_add(200);
        let mut roll = seed ^ tick.wrapping_mul(0x9e3779b97f4a7c15); roll ^= roll >> 30; roll=roll.wrapping_mul(0xbf58476d1ce4e5b9); roll ^= roll >> 27; roll=roll.wrapping_mul(0x94d049bb133111eb); roll ^= roll >> 31;
        if roll % 100 < 10 { resting.fish_request=true; survey_queue.request(name); }
    }
    if !resting.fish_request && !resting.warm_request && resting.visit.is_none() && tick >= resting.visit_retry {
        // The source chooses looking at a workstation in nine of one hundred idle rolls.
        resting.visit_retry = tick.saturating_add(160);
        let mut roll = seed ^ tick.wrapping_mul(0x9e3779b97f4a7c15);
        roll ^= roll >> 30;
        roll = roll.wrapping_mul(0xbf58476d1ce4e5b9);
        roll ^= roll >> 27;
        roll = roll.wrapping_mul(0x94d049bb133111eb);
        roll ^= roll >> 31;
        if roll % 100 < 9 && *budget > 0 {
            *budget -= 1;
            let mut here = player.mob.clone();
            here.position = horizon_core::geometry::Vec3::new(current[0], current[1], current[2]);
            resting.visit = find_visit(game, &here, anchor, roll);
            if resting.visit.is_none() {
                survey_queue.request(name);
            }
        }
    }
    if let Some(visit) = &mut resting.visit {
        let [x, y, z] = visit.target;
        let valid = game.world.is_loaded_at(x, y, z)
            && game
                .res
                .facts()
                .get(game.world.block(x, y, z))
                .name
                .as_ref()
                == visit.block.as_str();
        if !valid {
            resting.visit = None;
            return;
        }
        while visit.cursor < visit.route.len() {
            let target = visit.route[visit.cursor];
            let dx = target[0] - current[0];
            let dz = target[2] - current[2];
            let distance = dx.hypot(dz);
            if distance < 0.02 {
                visit.cursor += 1;
                continue;
            }
            let amount = distance.min(0.11);
            let next = [
                current[0] + dx / distance * amount,
                target[1],
                current[2] + dz / distance * amount,
            ];
            if within_roam(next, anchor) && safe_resting_step(game, &player.mob, next) {
                player
                    .motion
                    .local_step(next, (-dx).atan2(dz).to_degrees() as f32);
            } else {
                resting.visit = None;
            }
            return;
        }
        if visit.until == 0 {
            visit.until = tick.saturating_add(100 + seed % 140);
        }
        if tick >= visit.until {
            resting.visit = None;
            return;
        }
        let dx = f64::from(x) + 0.5 - current[0];
        let dz = f64::from(z) + 0.5 - current[2];
        player.mob.extra.passenger = false;
        player
            .motion
            .local_step(current, (-dx).atan2(dz).to_degrees() as f32);
        return;
    }
    if resting.needs_plan(tick) && *budget > 0 {
        *budget -= 1;
        let id = uuid_words(horizon_protocol::crypto::offline_uuid(name));
        let mut at_anchor = player.mob.clone();
        at_anchor.position = horizon_core::geometry::Vec3::new(anchor[0], anchor[1], anchor[2]);
        resting.set_plan(ground_plan(game, &at_anchor, id, true), tick);
    }
    let (next, yaw, seated) =
        resting
            .next(current, tick)
            .unwrap_or((current, player.motion.head_yaw, false));
    let safe = safe_resting_step(game, &player.mob, next);
    if safe {
        player.mob.extra.passenger = seated && game.world.day_time.rem_euclid(24000) < 12000;
        player.motion.local_step(next, yaw);
    } else {
        resting.set_plan(None, tick);
        player
            .motion
            .report(current, player.motion.head_yaw, 0., false);
    }
}

fn animate_player(player: &mut FarPlayer) {
    let walk = player.motion.tick();
    let mob = &mut player.mob;
    let [x, y, z] = player.motion.position;
    let [px, py, pz] = player.motion.previous;
    mob.previous = horizon_core::geometry::Vec3::new(px, py, pz);
    mob.position = horizon_core::geometry::Vec3::new(x, y, z);
    mob.extra.previous_velocity = mob.velocity;
    mob.velocity = horizon_core::geometry::Vec3::new(x - px, y - py, z - pz);
    mob.previous_body_yaw = mob.body_yaw;
    mob.body_yaw = if player.guard.is_some() || (player.strike.is_some() && !player.reported_riding)
    {
        player.motion.head_yaw
    } else {
        player
            .mount
            .as_ref()
            .map_or(player.motion.body_yaw, |mount| mount.yaw + mount.rider_yaw)
    };
    mob.previous_yaw = mob.yaw;
    mob.yaw = player.motion.head_yaw;
    mob.previous_head_yaw = mob.head_yaw;
    mob.head_yaw = player.motion.head_yaw;
    mob.previous_head_pitch = mob.head_pitch;
    mob.head_pitch = player.motion.pitch;
    mob.previous_limb_speed = mob.limb_speed;
    mob.limb_speed += (walk - mob.limb_speed) * 0.4;
    mob.limb_position += mob.limb_speed;
    mob.extra.fall_flying = player.motion.gliding;
    mob.tick_avatar_pose(false);
    if player.resting.is_some() && mob.extra.passenger && !player.reported_riding {
        // The native seated pose assumes a raised vehicle seat; lower only its visual copy.
        mob.position.y -= 0.5;
        mob.previous.y -= 0.5;
    }
    mob.age = mob.age.wrapping_add(1);
}

fn player_in_range(player: &FarPlayer, camera: glam::DVec3) -> bool {
    let p = player.mob.position;
    living_horizon::figures().players
        && living_horizon::distances::within(
            (glam::DVec3::new(p.x, p.y, p.z) - camera).length_squared(),
            living_horizon::distances().players,
        )
}

/// Select figures once so every player and its mount share the same limit.
fn selected_players<'a>(
    game: &Game<'_>,
    state: &'a State,
    camera: glam::DVec3,
    active: bool,
) -> Vec<&'a FarPlayer> {
    let live: HashSet<_> = game
        .mobs
        .iter()
        .filter_map(|m| game.remote_player_name(m.id))
        .collect();
    let rank = |name: &'a String, player: &'a FarPlayer| {
        if live.contains(name.as_str()) || !player_in_range(player, camera) {
            return None;
        }
        let p = player.mob.position;
        Some((
            (glam::DVec3::new(p.x, p.y, p.z) - camera).length_squared(),
            name.as_str(),
            player,
        ))
    };
    let mut online: Vec<_> = state
        .online_players
        .iter()
        .filter(|_| active)
        .filter_map(|(name, player)| rank(name, player))
        .collect();
    let mut offline: Vec<_> = state
        .offline_players
        .iter()
        .filter(|(name, _)| {
            !active
                || !state
                    .online_players
                    .keys()
                    .any(|online| online.eq_ignore_ascii_case(name))
        })
        .filter_map(|(name, player)| rank(name, player))
        .collect();
    living_horizon::distances::nearest(&mut online, 256);
    living_horizon::distances::nearest(&mut offline, living_horizon::offline_limit());
    online
        .into_iter()
        .chain(offline)
        .map(|(_, _, player)| player)
        .collect()
}

fn draw_boats(
    game: &Game<'_>,
    state: &State,
    camera: glam::DVec3,
    alpha: f64,
    active: bool,
    players: &[&FarPlayer],
    out: &mut Vec<horizon_client::mesher::Vertex>,
) {
    use horizon_client::mobs::anim::Poses;
    let live: HashSet<_> = game
        .boats
        .iter()
        .filter_map(|b| game.persist.uuids.get(&b.id).copied())
        .collect();
    let mut player_boats = Vec::new();
    let mut claimed = HashSet::new();
    for &player in players {
        let Some(boat) = &player.mount else { continue };
        let MountKind::Boat(kind) = &boat.kind else {
            continue;
        };
        if boat
            .vehicle
            .is_some_and(|id| live.contains(&id) || !claimed.insert(id))
        {
            continue;
        }
        let p = player.motion.previous;
        let q = player.motion.position;
        let rider = std::array::from_fn(|i| p[i] + (q[i] - p[i]) * alpha);
        let position = living_horizon::boats::mount_position(rider, boat.seat, boat.yaw);
        let distance = (glam::DVec3::from_array(position) - camera).length_squared();
        if living_horizon::distances::within(distance, living_horizon::distances().players) {
            player_boats.push((
                distance,
                BoatPicture {
                    kind: *kind,
                    position,
                    yaw: boat.yaw,
                    light: player.light,
                    underwater: false,
                },
            ));
        }
    }
    let mut hidden = live.clone();
    hidden.extend(claimed.iter().copied());
    if active {
        hidden.extend(state.shared_boats.keys().copied());
    }
    let shared = state
        .shared_boats
        .iter()
        .filter(|(id, _)| active && !live.contains(*id) && !claimed.contains(*id))
        .map(|(_, p)| p);
    let mut pictures: Vec<(f64, BoatPicture)> = shared
        .chain(state.boat_memories.distant(&hidden))
        .filter_map(|p| {
            let d = (glam::DVec3::from_array(p.position) - camera).length_squared();
            (living_horizon::figures().entities
                && living_horizon::distances::within(d, living_horizon::distances().entities))
            .then_some((d, p.clone()))
        })
        .collect();
    // The vanilla boat renderer stops at its entity-distance cutoff, even while tracked.
    let range = (1.375 + 0.5625 + 1.375) / 3.0 * 64.0 * game.view_scale();
    for boat in &game.boats {
        if !living_horizon::figures().entities {
            break;
        }
        if game.hides_as_camera(boat.id) {
            continue;
        }
        let p = boat.position;
        let d = (glam::DVec3::new(p.x, p.y, p.z) - camera).length_squared();
        if d < range * range
            || !living_horizon::distances::within(d, living_horizon::distances().entities)
        {
            continue;
        }
        let Some(kind) = living_horizon::boats::Kind::from_entity_id(&boat.entity_type()) else {
            continue;
        };
        let p = boat.previous;
        let q = boat.position;
        let pos = [
            p.x + (q.x - p.x) * alpha,
            p.y + (q.y - p.y) * alpha,
            p.z + (q.z - p.z) * alpha,
        ];
        let light = game.world.light(
            q.x.floor() as i32,
            (q.y + 0.3).floor() as i32,
            q.z.floor() as i32,
        );
        let packed = (u32::from(light >> 4) * 16) | ((u32::from(light & 15) * 16) << 8);
        pictures.push((
            d,
            BoatPicture {
                kind,
                position: pos,
                yaw: boat.previous_yaw + (boat.yaw - boat.previous_yaw) * alpha as f32,
                light: packed,
                underwater: boat.under_water(),
            },
        ));
    }
    pictures.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let mut poses = Poses::pooled();
    for (_, boat) in pictures.into_iter().take(256).chain(player_boats) {
        let models = if boat.kind.chest {
            &game.boat_models.chest_models
        } else {
            &game.boat_models.models
        };
        let Some(model) = models.get(boat.kind.wood) else {
            continue;
        };
        let sprite = format!(
            "entity/{}/{}",
            if boat.kind.chest {
                "chest_boat"
            } else {
                "boat"
            },
            boat.kind.wood
        );
        let Some(rect) = game.gui.atlas.sprites.get(&sprite) else {
            continue;
        };
        let uv = [rect.u0, rect.v0, rect.u1, rect.v1];
        let p = glam::DVec3::from_array(boat.position) - camera;
        let base = glam::Mat4::from_translation(p.as_vec3() + glam::Vec3::new(0.0, 0.375, 0.0))
            * glam::Mat4::from_rotation_y((180.0 - boat.yaw).to_radians())
            * glam::Mat4::from_scale(glam::Vec3::new(-1.0, -1.0, 1.0))
            * glam::Mat4::from_rotation_y(90f32.to_radians());
        poses.reset(model);
        for (side, name) in [(0usize, "left_paddle"), (1, "right_paddle")] {
            if poses.has(name) {
                let pose = poses.get(name);
                pose[3] = -std::f32::consts::PI * 5.0 / 24.0;
                pose[4] = if side == 1 { std::f32::consts::PI } else { 0.0 };
            }
        }
        let start = out.len();
        let posed = game.posed_vertices();
        game.mark_entity(start, &boat.kind.entity_id());
        horizon_client::mobs::render::draw(
            model,
            base,
            &poses,
            uv,
            0xffff_ffff,
            boat.light,
            0,
            out,
        );
        if let Some(patch) = game.boat_models.water_patch.as_ref()
            && boat.kind.wood != "bamboo"
            && !boat.underwater
        {
            let white = game.gui.atlas.sprites.get("horizon/white").map_or(uv, |r| {
                let (u, v) = ((r.u0 + r.u1) / 2.0, (r.v0 + r.v1) / 2.0);
                [u, v, u, v]
            });
            let mut patch_poses = Poses::pooled();
            patch_poses.reset(patch);
            horizon_client::mobs::render::draw(
                patch,
                base,
                &patch_poses,
                white,
                0xffff_ffff,
                boat.light,
                horizon_client::gfx::WATER_MASK_OVERLAY,
                out,
            );
        }
        game.lit_posed_entity(start..out.len(), posed);
    }
}

fn draw_player_carts(
    game: &Game<'_>,
    camera: glam::DVec3,
    alpha: f64,
    active: bool,
    players: &[&FarPlayer],
    out: &mut Vec<horizon_client::mesher::Vertex>,
) {
    if !active {
        return;
    }
    let Some((_, model)) = game
        .cart_models
        .models
        .iter()
        .find(|(kind, _)| kind.id() == "minecraft:minecart")
    else {
        return;
    };
    let Some(rect) = game.gui.atlas.sprites.get("entity/minecart/minecart") else {
        return;
    };
    let uv = [rect.u0, rect.v0, rect.u1, rect.v1];
    let live: HashSet<_> = game
        .carts
        .iter()
        .filter_map(|cart| game.persist.uuids.get(&cart.id).copied())
        .collect();
    let mut claimed = HashSet::new();
    let mut poses = horizon_client::mobs::anim::Poses::pooled();
    for &player in players {
        let Some(mount) = &player.mount else { continue };
        if !matches!(mount.kind, MountKind::Cart)
            || mount
                .vehicle
                .is_some_and(|id| live.contains(&id) || !claimed.insert(id))
        {
            continue;
        }
        let previous = player.motion.previous;
        let current = player.motion.position;
        let rider = std::array::from_fn(|i| previous[i] + (current[i] - previous[i]) * alpha);
        let position = living_horizon::boats::mount_position(rider, mount.seat, mount.yaw);
        let relative = glam::DVec3::from_array(position) - camera;
        if !living_horizon::distances::within(
            relative.length_squared(),
            living_horizon::distances().players,
        ) {
            continue;
        }
        let base =
            glam::Mat4::from_translation(relative.as_vec3() + glam::Vec3::new(0.0, 0.375, 0.0))
                * glam::Mat4::from_rotation_y((180.0 - mount.yaw).to_radians())
                * glam::Mat4::from_scale(glam::Vec3::new(-1.0, -1.0, 1.0));
        poses.reset(model);
        let start = out.len();
        let posed = game.posed_vertices();
        game.mark_entity(start, "minecraft:minecart");
        horizon_client::mobs::render::draw(
            model,
            base,
            &poses,
            uv,
            0xffff_ffff,
            player.light,
            0,
            out,
        );
        game.lit_posed_entity(start..out.len(), posed);
    }
}

// The original 3D flock models are boxes coloured by role. A white atlas
// sample supplies their solid colour without introducing a texture dependency.
fn bird_box(name: &str, lo: [f32; 3], hi: [f32; 3]) -> horizon_client::mobs::Part {
    use horizon_client::mobs::{Part, Polygon};
    let [x, y, z] = lo;
    let [a, b, c] = hi;
    let faces = [
        ([0., 0., -1.], [[x, y, z], [x, b, z], [a, b, z], [a, y, z]]),
        ([0., 0., 1.], [[a, y, c], [a, b, c], [x, b, c], [x, y, c]]),
        ([-1., 0., 0.], [[x, y, c], [x, b, c], [x, b, z], [x, y, z]]),
        ([1., 0., 0.], [[a, y, z], [a, b, z], [a, b, c], [a, y, c]]),
        ([0., 1., 0.], [[x, b, z], [x, b, c], [a, b, c], [a, b, z]]),
        ([0., -1., 0.], [[x, y, c], [x, y, z], [a, y, z], [a, y, c]]),
    ];
    Part {
        name: name.into(),
        pose: [0., 0., 0., 0., 0., 0., 1., 1., 1.],
        polygons: faces
            .into_iter()
            .map(|(normal, points)| Polygon {
                normal,
                vertices: points.map(|p| [p[0], p[1], p[2], 0., 0.]),
                cull_back: false,
            })
            .collect(),
        children: Vec::new(),
    }
}
struct BirdModel {
    body: Vec<(horizon_client::mobs::Part, u32)>,
    wings: Vec<(horizon_client::mobs::Part, f32, f32, u32)>,
    hinge: f32,
}
fn bird_model(species: living_horizon::birds::Species) -> BirdModel {
    use living_horizon::birds::Species;
    let goose = species == Species::Goose;
    let body = if species == Species::Raptor {
        vec![
            ([-2.25,-1.75,-4.],[2.25,1.75,4.],0x6b4a2cu32),
            ([-2.,-2.1,-3.],[2.,-1.4,3.5],0xd8c39a),
            ([-2.05,-2.2,0.],[2.05,-1.9,1.],0x8a6038),
            ([-1.75,-0.75,4.],[1.75,2.,7.],0x5e4026),
            ([-0.55,0.4,7.],[0.55,1.15,7.5],0xe3b640),
            ([-0.5,0.1,7.5],[0.5,1.,8.4],0x2a2a2a),
            ([-0.4,-0.3,8.],[0.4,0.1,8.4],0x2a2a2a),
            ([1.75,1.,5.6],[1.85,1.5,6.1],0x1a1208),
            ([-1.85,1.,5.6],[-1.75,1.5,6.1],0x1a1208),
            ([-1.75,-0.3,-8.5],[1.75,0.3,-4.],0x7a5634),
            ([-1.8,-0.35,-6.],[1.8,0.35,-5.6],0x4a3020),
            ([-1.8,-0.35,-7.6],[1.8,0.35,-7.2],0x4a3020),
        ]
    } else if species == Species::Robin {
        vec![([-1.3,-1.2,-2.5],[1.3,1.2,2.5],0x725743u32),([-1.15,-1.25,0.2],[1.15,0.6,2.6],0xc66a39),([-0.9,-0.2,2.],[0.9,1.5,3.8],0x755941),([-0.25,0.2,3.8],[0.25,0.6,4.7],0x42352b)]
    } else if species == Species::Tit {
        vec![([-1.2,-1.,-2.2],[1.2,1.,2.2],0xb3a357u32),([-1.,-0.1,1.7],[1.,1.5,3.5],0x344c61),([-0.25,0.2,3.5],[0.25,0.55,4.4],0x292c2f)]
    } else if species == Species::Duck {
        vec![([-2.,-1.4,-3.5],[2.,1.4,3.5],0x866d51u32),([-1.2,-0.1,2.6],[1.2,2.,4.7],0x355d3bu32),([-0.8,0.1,4.7],[0.8,0.6,6.],0xd5a038)]
    } else if species == Species::Gull {
        vec![([-1.9,-1.4,-3.8],[1.9,1.4,3.8],0xe8e8e4u32),([-1.15,-0.4,3.],[1.15,1.7,5.1],0xf3f3efu32),([-0.4,0.2,5.1],[0.4,0.65,6.6],0xd4a839u32),([-1.4,-0.3,-6.],[1.4,0.3,-3.8],0xc6c9cbu32)]
    } else if species == Species::Pigeon {
        vec![([-1.9,-1.5,-3.3],[1.9,1.5,3.3],0x858b90u32),([-1.2,-0.5,2.4],[1.2,1.8,4.6],0x656b72),([-0.35,0.2,4.6],[0.35,0.6,5.6],0x393c42),([-1.4,-0.3,-5.7],[1.4,0.3,-3.3],0x555b62)]
    } else if goose {
        vec![
            ([-2.5, -2., -5.], [2.5, 2., 5.], 0x7d6f5eu32),
            ([-2.25, -2.4, -3.], [2.25, -1.6, 4.5], 0xcfc4b2),
            ([-0.9, -0.5, 5.], [0.9, 1., 9.5], 0x151515),
            ([-1.1, -0.4, 9.5], [1.1, 1.6, 12.], 0x151515),
        ]
    } else {
        vec![
            ([-1.5, -1.25, -3.], [1.5, 1.25, 3.], 0x2b2d36u32),
            ([-1.25, -0.5, 2.5], [1.25, 1.75, 5.], 0x262730),
            ([-0.35, 0.1, 5.], [0.35, 0.7, 6.75], 0xd8b03c),
            ([-1.1, -0.4, -6.], [1.1, 0.3, -3.], 0x23242c),
        ]
    };
    let body = body
        .into_iter()
        .enumerate()
        .map(|(i, (lo, hi, rgb))| (bird_box(&format!("bird_body_{i}"), lo, hi), rgb))
        .collect();
    let (hinge, tip, segments): (f32,f32,Vec<(f32,f32,f32,f32,u32)>) = if species == Species::Raptor {
        (2.25,8.5,vec![(2.25,8.5,-3.,3.5,0x6b4a2c),(2.25,8.5,2.5,3.5,0x8a6a48),
            (8.5,13.,1.,2.6,0x3a2a1c),(8.5,12.5,-0.9,0.7,0x3a2a1c),(8.5,11.5,-2.8,-1.2,0x3a2a1c)])
    } else if matches!(species,Species::Robin|Species::Tit|Species::Duck) { (1.3,4.5,vec![(1.3,4.5,-1.5,1.7,if species==Species::Tit {0x536d78}else if species==Species::Duck {0x6c5a48}else{0x604c3e})]) }
    else if species == Species::Gull { (1.9,7.,vec![(1.9,7.,-1.6,2.,0xc3c6c8),(7.,10.,-1.5,1.8,0x35383b)]) }
    else if species == Species::Pigeon { (1.9,5.5,vec![(1.9,5.5,-1.8,2.,0x777e84),(5.5,8.,-1.6,1.8,0x555b63)]) }
    else if goose { (2.5,8.,vec![(2.5,8.,-1.5,2.,0x6e604f),(8.,12.,-1.5,2.,0x2e2a26)]) }
    else { (1.5,5.,vec![(1.5,5.,-1.5,2.,0x30323c),(5.,8.,-1.5,2.,0x1e1f26)]) };
    let mut wings = Vec::new();
    for side in [-1.0f32, 1.0] {
        for (index, &(inner,outer,z0,z1,rgb)) in segments.iter().enumerate() {
            let (lo,hi) = if side>0. { ([inner,-0.3,z0],[outer,0.3,z1]) } else { ([-outer,-0.3,z0],[-inner,0.3,z1]) };
            wings.push((bird_box(&format!("wing_{side}_{index}"),lo,hi),side,if inner>=tip {tip} else {0.},rgb));
        }
    }
    BirdModel { body, wings, hinge }
}
thread_local! { static BIRD_MODELS: [BirdModel; 8] = [bird_model(living_horizon::birds::Species::Starling),bird_model(living_horizon::birds::Species::Goose),bird_model(living_horizon::birds::Species::Raptor),bird_model(living_horizon::birds::Species::Pigeon),bird_model(living_horizon::birds::Species::Gull),bird_model(living_horizon::birds::Species::Robin),bird_model(living_horizon::birds::Species::Tit),bird_model(living_horizon::birds::Species::Duck)]; }
fn draw_saucer(game:&Game<'_>,f:living_horizon::ufo::UfoFrame,camera:glam::DVec3,alpha:f64,out:&mut Vec<horizon_client::mesher::Vertex>) {
    use horizon_client::mobs::anim::Poses;
    let Some(rect)=game.gui.atlas.sprites.get("horizon/white") else{return;};let u=(rect.u0+rect.u1)*0.5;let v=(rect.v0+rect.v1)*0.5;let uv=[u,v,u,v];
    let p=glam::DVec3::from_array(f.previous).lerp(glam::DVec3::from_array(f.position),alpha)-camera;let reach=f64::from(horizon_client::camera::depth_far(game.terrain_distance(),game.settings.cloud_range))*0.95;let pull=if p.length()>reach {reach/p.length()}else{1.};let base=glam::Mat4::from_translation((p*pull).as_vec3())*glam::Mat4::from_scale(glam::Vec3::splat(pull as f32))*glam::Mat4::from_rotation_y((-f.heading).to_radians())*glam::Mat4::from_rotation_x(f.tilt.to_radians())*glam::Mat4::from_rotation_y(f.spin.to_radians());
    let mut poses=Poses::pooled();let start=out.len();let posed=game.posed_vertices();game.mark_entity(start,"livinghorizon:scene");
    let mut box_part=|lo:[f32;3],hi:[f32;3],rgb:u32,light:u32| {let part=bird_box("scene_box",lo.map(|x|x*16.),hi.map(|x|x*16.));poses.reset(&part);let color=0xff000000|((rgb&255)<<16)|(rgb&0xff00)|((rgb>>16)&255);horizon_client::mobs::render::draw(&part,base,&poses,uv,color,light,0,out);};
    box_part([-4.,-1.6,-4.],[4.,-0.6,4.],0x696c76,240);box_part([-7.,-0.6,-7.],[7.,0.4,7.],0xc4c8d0,240);box_part([-5.,0.4,-5.],[5.,1.4,5.],0xa8acb6,240);box_part([-2.5,1.4,-2.5],[2.5,3.6,2.5],0x82d7eb,240);box_part([-2.,-2.1,-2.],[2.,-1.6,2.],0x96ffb4,240);
    for i in 0..8 {let a=i as f32*std::f32::consts::TAU/8.;let x=a.cos()*7.2;let z=a.sin()*7.2;let colours=[0xff4646,0xffdc46,0x5aff78];let color=colours[(i+(f.spin as usize/35))%3];box_part([x-0.45,-0.45,z-0.45],[x+0.45,0.35,z+0.45],color,240);}
    game.lit_posed_entity(start..out.len(),posed);
    if f.beam>0.01 {
        let beam_start=out.len();game.mark_translucent_entity(beam_start,"livinghorizon:scene_beam");
        let world_center=glam::DVec3::from_array(f.previous).lerp(glam::DVec3::from_array(f.position),alpha);let center=camera+(world_center-camera)*pull;let bottom=center.y-(world_center.y-f.ground[1])*pull;
        let corners=[[-1.,-1.],[1.,-1.],[1.,1.],[-1.,1.]];
        let top_alpha=(110.*f.beam).clamp(0.,255.) as u32;let bottom_alpha=top_alpha/3;
        for i in 0..4 {let a=corners[i];let b=corners[(i+1)%4];
            for (x,y,z,opacity) in [(a[0]*2.,center.y-2.1*pull,a[1]*2.,top_alpha),(b[0]*2.,center.y-2.1*pull,b[1]*2.,top_alpha),(b[0]*3.6,bottom,b[1]*3.6,bottom_alpha),(a[0]*3.6,bottom,a[1]*3.6,bottom_alpha)] {
                let point=glam::DVec3::new(center.x+x*pull,y,center.z+z*pull)-camera;out.push(horizon_client::mesher::Vertex{normal:[0;4],pos:point.as_vec3().to_array(),uv:[u,v],layer:0,color:(opacity<<24)|0x00beffaa,light:240,glint_uv:[0.,0.]});
            }
        }game.lit_posed_entity(beam_start..out.len(),posed);
    }
}
fn draw_herobrine_eyes(game:&Game<'_>,f:living_horizon::herobrine::Frame,camera:glam::DVec3,alpha:f64,out:&mut Vec<horizon_client::mesher::Vertex>) {
    use horizon_client::mobs::anim::Poses;
    let Some(rect)=game.gui.atlas.sprites.get("horizon/white") else{return;};let u=(rect.u0+rect.u1)*0.5;let v=(rect.v0+rect.v1)*0.5;let uv=[u,v,u,v];
    let p=glam::DVec3::from_array(f.position)-camera;let reach=f64::from(horizon_client::camera::depth_far(game.terrain_distance(),game.settings.cloud_range))*0.95;let pull=if p.length()>reach {reach/p.length()}else{1.};
    let yaw=f.previous_yaw+(f.yaw-f.previous_yaw)*alpha as f32;let base=glam::Mat4::from_translation((p*pull).as_vec3())*glam::Mat4::from_scale(glam::Vec3::splat(pull as f32))*glam::Mat4::from_rotation_y((-yaw).to_radians());
    let pixel=0.9375f32/16.;let middle=(1.501*16.+3.5)*pixel;let start=out.len();let posed=game.posed_vertices();game.mark_entity(start,"livinghorizon:figure_eyes");let mut poses=Poses::pooled();
    for side in [-1.,1.] {let center=side*2.*pixel;let part=bird_box("eyes",[(center-pixel)*16.,(middle-0.5*pixel)*16.,4.05*pixel*16.],[(center+pixel)*16.,(middle+0.5*pixel)*16.,4.25*pixel*16.]);poses.reset(&part);horizon_client::mobs::render::draw(&part,base,&poses,uv,0xffffffff,240,0,out);}
    game.lit_posed_entity(start..out.len(),posed);
}
fn forest_figure_light(game:&Game<'_>,position:[f64;3])->u32 {
    let x=position[0].floor() as i32;let y=(position[1]+0.1).floor() as i32;let z=position[2].floor() as i32;
    if !game.world.is_loaded_at(x,y,z){return 240;}
    living_horizon::bigfoot::packed_light([game.world.light(x,y,z),game.world.light(x,y+1,z),game.world.light(x,y+2,z)])
}
fn draw_sea(game:&Game<'_>,sea:&living_horizon::sea_creature::SeaCreature,camera:glam::DVec3,alpha:f64,out:&mut Vec<horizon_client::mesher::Vertex>) {
    use horizon_client::mobs::anim::Poses;let Some(rect)=game.gui.atlas.sprites.get("horizon/white") else{return;};let u=(rect.u0+rect.u1)*0.5;let v=(rect.v0+rect.v1)*0.5;let uv=[u,v,u,v];let position=sea.position(alpha as f32);let p=glam::DVec3::from_array(position)-camera;let reach=f64::from(horizon_client::camera::depth_far(game.terrain_distance(),game.settings.cloud_range))*0.95;let pull=if p.length()>reach{reach/p.length()}else{1.};let geometry=sea.geometry(alpha as f32);let base=glam::Mat4::from_translation((p*pull).as_vec3())*glam::Mat4::from_scale(glam::Vec3::splat(pull as f32))*glam::Mat4::from_rotation_y((-sea.yaw()).to_radians())*glam::Mat4::from_rotation_x(geometry.tail_angle.to_radians());let light=forest_figure_light(game,position);let start=out.len();let posed=game.posed_vertices();game.mark_entity(start,"livinghorizon:sea_creature");let mut poses=Poses::pooled();
    for part in geometry.boxes {let shape=bird_box("sea_creature",part.min.map(|x|x*16.),part.max.map(|x|x*16.));poses.reset(&shape);let c=part.color;let color=0xff000000|((c&255)<<16)|(c&0xff00)|((c>>16)&255);horizon_client::mobs::render::draw(&shape,base,&poses,uv,color,light,0,out);}
    game.lit_posed_entity(start..out.len(),posed);
}
fn draw_bigfoot(game:&Game<'_>,f:living_horizon::bigfoot::Frame,camera:glam::DVec3,alpha:f64,out:&mut Vec<horizon_client::mesher::Vertex>) {
    use horizon_client::mobs::anim::Poses;let Some(rect)=game.gui.atlas.sprites.get("horizon/white") else{return;};let u=(rect.u0+rect.u1)*0.5;let v=(rect.v0+rect.v1)*0.5;let uv=[u,v,u,v];
    let p=glam::DVec3::from_array(f.previous).lerp(glam::DVec3::from_array(f.position),alpha)-camera;let reach=f64::from(horizon_client::camera::depth_far(game.terrain_distance(),game.settings.cloud_range))*0.95;let pull=if p.length()>reach {reach/p.length()}else{1.};
    let base=glam::Mat4::from_translation((p*pull).as_vec3())*glam::Mat4::from_scale(glam::Vec3::splat(pull as f32))*glam::Mat4::from_rotation_y((-f.yaw).to_radians());
    let light=forest_figure_light(game,f.position);let start=out.len();let posed=game.posed_vertices();game.mark_entity(start,"livinghorizon:forest_figure");let mut poses=Poses::pooled();
    let mut draw=|transform:glam::Mat4,lo:[f32;3],hi:[f32;3],color:u32| {let part=bird_box("forest_figure",lo.map(|x|x*16.),hi.map(|x|x*16.));poses.reset(&part);horizon_client::mobs::render::draw(&part,transform,&poses,uv,0xff000000|((color&255)<<16)|(color&0xff00)|((color>>16)&255),light,0,out);};
    let (fur,under,tips,skin,crease,eye,glint)=(0x6b4a2e,0x4a321f,0x8c6a47,0x9c7a5c,0x6e5240,0x120b06,0xd8c8a0);let swing=((f.age as f32+alpha as f32)*0.075*2.2).sin()*28.;
    for side in [-1f32,1.] {let leg_swing=if side<0. {swing}else{-swing};let knee=12.+(-leg_swing).max(0.)*0.9;
        let thigh=base*glam::Mat4::from_translation(glam::Vec3::new(side*0.29,1.08,0.))*glam::Mat4::from_rotation_x((leg_swing-8.).to_radians());
        draw(thigh,[-0.2,-0.5,-0.21],[0.2,0.05,0.21],fur);draw(thigh,[-0.22,-0.475,-0.27],[0.22,-0.1,-0.18],under);
        let shin=thigh*glam::Mat4::from_translation(glam::Vec3::new(0.,-0.46,0.))*glam::Mat4::from_rotation_x(knee.to_radians());
        draw(shin,[-0.19,-0.5,-0.2],[0.19,0.02,0.2],fur);draw(shin,[-0.21,-0.275,-0.224],[0.21,-0.05,0.08],under);
        let foot=shin*glam::Mat4::from_translation(glam::Vec3::new(0.,-0.47,0.))*glam::Mat4::from_rotation_x((-(knee+leg_swing-8.)).to_radians());
        draw(foot,[-0.21,-0.14,-0.18],[0.21,0.,0.42],under);draw(foot,[-0.19,-0.13,0.42],[0.19,-0.04,0.45],crease);
    }
    let body=base*glam::Mat4::from_translation(glam::Vec3::new(0.,1.08,0.))*glam::Mat4::from_rotation_x(16f32.to_radians());
    for (lo,hi,color) in [([-0.45,-0.05,-0.3],[0.45,0.5,0.3],fur),([-0.55,0.45,-0.34],[0.55,1.1,0.34],fur),([-0.58,0.85,-0.4],[0.58,1.16,0.18],under),([-0.62,0.95,-0.3],[0.62,1.06,0.36],tips),([-0.36,0.55,0.34],[0.36,0.95,0.37],skin),([-0.2,0.1,0.3],[0.2,0.42,0.32],crease),([-0.3,0.2,-0.36],[0.3,0.75,-0.3],under)] {draw(body,lo,hi,color);}
    let head_yaw=f.previous_head_yaw+(f.head_yaw-f.previous_head_yaw)*alpha as f32;let head=body*glam::Mat4::from_translation(glam::Vec3::new(0.,1.08,0.16))*glam::Mat4::from_rotation_x((-13.6f32).to_radians())*glam::Mat4::from_rotation_y((-head_yaw).to_radians());let h=0.32f32;
    for (lo,hi,color) in [([-h,0.,-h],[h,2.*h,0.95*h],fur),([-0.35*h,2.*h,-h],[0.35*h,2.35*h,0.2*h],under),([-1.12*h,0.95*h,-0.15*h],[-h,1.3*h,0.15*h],crease),([h,0.95*h,-0.15*h],[1.12*h,1.3*h,0.15*h],crease),([-1.08*h,0.1*h,0.3*h],[-0.8*h,h,1.02*h],tips),([0.8*h,0.1*h,0.3*h],[1.08*h,h,1.02*h],tips),([-0.78*h,0.15*h,0.95*h],[0.78*h,1.4*h,0.97*h],skin),([-0.85*h,1.25*h,0.95*h],[0.85*h,1.55*h,1.12*h],under),([-0.58*h,0.98*h,0.97*h],[-0.18*h,1.22*h,0.98*h],eye),([0.18*h,0.98*h,0.97*h],[0.58*h,1.22*h,0.98*h],eye),([-0.4*h,1.12*h,0.98*h],[-0.3*h,1.2*h,0.99*h],glint),([0.3*h,1.12*h,0.98*h],[0.4*h,1.2*h,0.99*h],glint),([-0.5*h,0.2*h,0.97*h],[0.5*h,0.95*h,1.15*h],skin),([-0.28*h,0.62*h,1.15*h],[0.28*h,0.82*h,1.2*h],crease),([-0.32*h,0.32*h,1.15*h],[0.32*h,0.38*h,1.16*h],eye)] {draw(head,lo,hi,color);}
    for side in [-1f32,1.] {let arm_swing=if side<0. {-swing}else{swing};let arm=body*glam::Mat4::from_translation(glam::Vec3::new(side*0.66,0.98,0.02))*glam::Mat4::from_rotation_x((-16.+arm_swing-4.).to_radians())*glam::Mat4::from_rotation_z((side*7.).to_radians());
        draw(arm,[-0.17,-0.68,-0.17],[0.17,0.08,0.17],fur);draw(arm,[-0.2125,-0.204,-0.2125],[0.2125,0.12,0.2125],tips);
        let fore=arm*glam::Mat4::from_translation(glam::Vec3::new(0.,-0.64,0.))*glam::Mat4::from_rotation_x((-14.-(-arm_swing).max(0.)*0.5).to_radians());
        draw(fore,[-0.1836,-0.66,-0.1836],[0.1836,0.02,0.1836],fur);draw(fore,[side*0.034-0.153,-0.561,-0.238],[side*0.034+0.153,-0.099,-0.136],under);draw(fore,[-0.1785,-0.9,-0.153],[0.1785,-0.64,0.204],skin);draw(fore,[-0.153,-0.96,0.034],[0.153,-0.88,0.1955],crease);draw(fore,[-side*0.2125-0.0425,-0.78,0.085],[-side*0.2125+0.0425,-0.64,0.187],skin);
    }
    game.lit_posed_entity(start..out.len(),posed);
}
fn draw_waver(game:&Game<'_>,f:living_horizon::waver::Frame,camera:glam::DVec3,alpha:f64,out:&mut Vec<horizon_client::mesher::Vertex>) {
    use horizon_client::mobs::anim::Poses;let Some(rect)=game.gui.atlas.sprites.get("horizon/white") else{return;};let u=(rect.u0+rect.u1)*0.5;let v=(rect.v0+rect.v1)*0.5;let uv=[u,v,u,v];
    let p=glam::DVec3::from_array(f.position)-camera;let reach=f64::from(horizon_client::camera::depth_far(game.terrain_distance(),game.settings.cloud_range))*0.95;let pull=if p.length()>reach {reach/p.length()}else{1.};let yaw=f.previous_yaw+(f.yaw-f.previous_yaw)*alpha as f32;
    let base=glam::Mat4::from_translation((p*pull).as_vec3())*glam::Mat4::from_scale(glam::Vec3::splat(pull as f32))*glam::Mat4::from_rotation_y((-yaw).to_radians());let start=out.len();let posed=game.posed_vertices();game.mark_entity(start,"livinghorizon:waver");let mut poses=Poses::pooled();
    for (lo,hi) in [([-0.25,0.75,-0.125],[0.25,1.5,0.125]),([-0.25,1.5,-0.25],[0.25,2.,0.25]),([-0.25,0.,-0.125],[0.,0.75,0.125]),([0.,0.,-0.125],[0.25,0.75,0.125]),([0.25,0.705,-0.125],[0.5,1.425,0.125])] {let part=bird_box("waver",lo.map(|x|x*16.),hi.map(|x|x*16.));poses.reset(&part);horizon_client::mobs::render::draw(&part,base,&poses,uv,0xff16161a,240,0,out);}
    let part=bird_box("waver_arm",[-4.,-11.52,-2.],[0.,0.,2.]);poses.reset(&part);let joint=glam::Vec3::new(-0.25,1.425,0.);let angle=living_horizon::waver::arm_angle(f.age as f32+alpha as f32).to_radians();let transform=base*glam::Mat4::from_translation(joint)*glam::Mat4::from_rotation_z(angle);
    horizon_client::mobs::render::draw(&part,transform,&poses,uv,0xff16161a,240,0,out);game.lit_posed_entity(start..out.len(),posed);
}
/// A real campfire block model in the scene, without modifying the world.
fn draw_sect_fire(game:&Game<'_>,scene:&living_horizon::sect::Sect,camera:glam::DVec3,out:&mut Vec<horizon_client::mesher::Vertex>) {
    let registry=&game.pack.assets.registry;let Some(mut state)=registry.default_state("minecraft:campfire").and_then(|id|registry.state(id)).cloned() else{return;};
    if let Some(lit)=state.properties.get_mut("lit"){*lit=scene.fire_on.to_string();}let Some(id)=registry.id(&state) else{return;};
    let p=glam::DVec3::from_array(scene.fire).floor()-camera;let reach=f64::from(horizon_client::camera::depth_far(game.terrain_distance(),game.settings.cloud_range))*0.95;let pull=if p.length()>reach {reach/p.length()}else{1.};
    let transform=glam::Mat4::from_translation((p*pull).as_vec3())*glam::Mat4::from_scale(glam::Vec3::splat(pull as f32));let start=out.len();game.block_model_vertices(id,42,transform,0xf0f0,true,out);game.lit_block_entity(start..out.len());
}
/// Reusable sloped paper panels and glowing core for a sky lantern.
fn lantern_panel(layer:usize)->horizon_client::mobs::Part {
    use horizon_client::mobs::{Part,Polygon};let rings=[(0f32,0.275*0.62),(0.7*0.55,0.275),(0.7*0.9,0.275*0.9),(0.7,0.275*0.6)];let (y0,r0)=rings[layer];let (y1,r1)=rings[layer+1];let mut polygons=Vec::new();
    for (nx,nz) in [(0f32,1f32),(1.,0.),(0.,-1.),(-1.,0.)]{let p=[[nx*r0-nz*r0,y0,nz*r0+nx*r0],[nx*r0+nz*r0,y0,nz*r0-nx*r0],[nx*r1+nz*r1,y1,nz*r1-nx*r1],[nx*r1-nz*r1,y1,nz*r1+nx*r1]];polygons.push(Polygon{normal:[nx,0.,nz],vertices:p.map(|v|[v[0]*16.,v[1]*16.,v[2]*16.,0.,0.]),cull_back:false});}
    if layer==2 {let p=[[-r1,y1,-r1],[-r1,y1,r1],[r1,y1,r1],[r1,y1,-r1]];polygons.push(Polygon{normal:[0.,1.,0.],vertices:p.map(|v|[v[0]*16.,v[1]*16.,v[2]*16.,0.,0.]),cull_back:false});}
    Part{name:"lantern_paper".into(),pose:[0.,0.,0.,0.,0.,0.,1.,1.,1.],polygons,children:Vec::new()}
}
struct LanternModels {paper:[horizon_client::mobs::Part;3],flame:horizon_client::mobs::Part,air:horizon_client::mobs::Part,frame:[horizon_client::mobs::Part;4],halo:horizon_client::mobs::Part}
thread_local! {static LANTERN_MODELS: LanternModels = {let o=0.275f32*0.62;let box_part=|name,lo:[f32;3],hi:[f32;3]|bird_box(name,lo.map(|x|x*16.),hi.map(|x|x*16.));LanternModels{paper:[lantern_panel(0),lantern_panel(1),lantern_panel(2)],flame:box_part("lantern_flame",[-0.05,0.06,-0.05],[0.05,0.22,0.05]),air:box_part("lantern_air",[-0.11,0.04,-0.11],[0.11,0.31,0.11]),frame:[box_part("lantern_frame",[-o-0.015,0.,-o-0.015],[o+0.015,0.025,-o+0.015]),box_part("lantern_frame",[-o-0.015,0.,o-0.015],[o+0.015,0.025,o+0.015]),box_part("lantern_frame",[-o-0.015,0.,-o],[-o+0.015,0.025,o]),box_part("lantern_frame",[o-0.015,0.,-o],[o+0.015,0.025,o])],halo:box_part("lantern_halo",[-0.34375,-0.056,-0.34375],[0.34375,0.756,0.34375])}};}
fn draw_lanterns(game:&Game<'_>,scene:&living_horizon::lanterns::Lanterns,camera:glam::DVec3,alpha:f64,out:&mut Vec<horizon_client::mesher::Vertex>) {
    use horizon_client::mobs::anim::Poses;let Some(rect)=game.gui.atlas.sprites.get("horizon/white") else{return;};let uv=[(rect.u0+rect.u1)*0.5,(rect.v0+rect.v1)*0.5,(rect.u0+rect.u1)*0.5,(rect.v0+rect.v1)*0.5];let h=game.renderer.as_ref().map_or(720,|r|r.config.height).max(1);let pixels=f64::from(h)/(2.*(f64::from(game.settings.fov)*0.5).to_radians().tan());let reach=f64::from(horizon_client::camera::depth_far(game.terrain_distance(),game.settings.cloud_range))*0.95;
    let start=out.len();let posed=game.posed_vertices();game.mark_translucent_entity(start,"livinghorizon:sky_lanterns");let mut poses=Poses::pooled();LANTERN_MODELS.with(|models|{for sample in scene.samples(alpha as f32){let p=glam::DVec3::from_array(sample.position)-camera;let distance=p.length();if !distance.is_finite()||distance<=0.{continue;}let pull=if distance>reach{reach/distance}else{1.};let grow=(distance*3./pixels/0.55).max(1.)*pull;let transform=glam::Mat4::from_translation((p*pull).as_vec3())*glam::Mat4::from_scale(glam::Vec3::splat(grow as f32))*glam::Mat4::from_rotation_x(sample.tip_x.to_radians())*glam::Mat4::from_rotation_z(sample.tip_z.to_radians())*glam::Mat4::from_translation(glam::Vec3::new(0.,-0.35,0.));
        let mut draw=|part:&horizon_client::mobs::Part,r:f32,g:f32,b:f32,a:f32|{poses.reset(part);let pack=|v:f32|v.round().clamp(0.,255.) as u32;let color=(pack(a)<<24)|(pack(b)<<16)|(pack(g)<<8)|pack(r);horizon_client::mobs::render::draw(part,transform,&poses,uv,color,0xf0f0,0,out);};let alpha=sample.alpha;let flicker=sample.flicker;draw(&models.flame,255.,245.,190.,255.*alpha);draw(&models.air,255.,200.,90.,110.*alpha);for i in 0..3{let lit=1.-0.12*i as f32;draw(&models.paper[i],255.*flicker*lit,sample.green*flicker*lit,70.*flicker*lit,205.*alpha);}for part in &models.frame{draw(part,70.,40.,20.,255.*alpha);}draw(&models.halo,255.,sample.green*0.85,60.,22.*alpha*flicker);
    }});
    // Lantern paper and flame use the emissive entity layer: keep their baked color
    // instead of applying directional entity shading on top of full light.
    for vertex in &mut out[start..] { vertex.normal[3]=0; }
    game.lit_posed_entity(start..out.len(),posed);
}
/// Reuse the real player gliding and elytra animation instead of a separate wing model.
fn glider_player(game:&Game<'_>,frame:living_horizon::glider::Frame,skin_index:u8)->Option<Mob> {
    let kind=game.res.player_type().clone()?;let p=frame.position;let mut mob=Mob::new_remote(u32::MAX-18,kind,horizon_core::geometry::Vec3::new(p[0],p[1],p[2]),frame.yaw);let skin=horizon_client::tab_list::default_skin(u128::from(skin_index));mob.skin=Some(skin.to_owned());mob.slim=skin.contains("/slim/");mob.extra.set_slot_stack(horizon_items::equipment::CHEST,Some(horizon_items::items::ItemStack::new("minecraft:elytra",1)));mob.extra.fall_flying=true;mob.extra.fall_fly_ticks=20;update_glider_player(&mut mob,frame);Some(mob)
}
fn update_glider_player(mob:&mut Mob,frame:living_horizon::glider::Frame) {
    let v=|p:[f64;3]|horizon_core::geometry::Vec3::new(p[0],p[1],p[2]);mob.position=v(frame.position);mob.previous=v(frame.previous);mob.extra.previous_velocity=mob.velocity;mob.velocity=v(frame.velocity);mob.yaw=frame.yaw;mob.previous_yaw=frame.previous_yaw;mob.body_yaw=frame.yaw;mob.previous_body_yaw=frame.previous_yaw;mob.head_yaw=frame.yaw;mob.previous_head_yaw=frame.previous_yaw;mob.head_pitch=frame.pitch;mob.previous_head_pitch=frame.previous_pitch;mob.extra.fall_flying=true;mob.tick_avatar_pose(false);mob.age=frame.age;
}
/// Reuse the player renderer's own spyglass pose and held-item geometry.
fn watcher_player(game:&Game<'_>,frame:living_horizon::watcher::Frame,skin_index:u8)->Option<Mob> {
    let kind=game.res.player_type().clone()?;let p=frame.position;let mut mob=Mob::new_remote(u32::MAX-17,kind,horizon_core::geometry::Vec3::new(p[0],p[1],p[2]),frame.yaw);
    mob.yaw=frame.yaw;mob.previous_yaw=frame.yaw;mob.body_yaw=frame.yaw;mob.previous_body_yaw=frame.yaw;mob.head_yaw=frame.yaw;mob.previous_head_yaw=frame.yaw;mob.head_pitch=frame.pitch;mob.previous_head_pitch=frame.pitch;mob.age=frame.age;
    let skin=horizon_client::tab_list::default_skin(u128::from(skin_index));mob.skin=Some(skin.to_owned());mob.slim=skin.contains("/slim/");mob.extra.set_slot_stack(horizon_items::equipment::MAINHAND,Some(horizon_items::items::ItemStack::new("minecraft:spyglass",1)));
    mob.extra.using_item=if frame.raised {1}else{0};mob.extra.use_animation=if frame.raised {horizon_core::use_animation::UseAnimation::Spyglass}else{horizon_core::use_animation::UseAnimation::None};Some(mob)
}
/// A statue uses the game's player model and its original stone skin; moves are never interpolated.
fn statue_player(game:&Game<'_>,frame:living_horizon::statue::Frame,look:usize)->Option<Mob> {
    let kind=game.res.player_type().clone()?;let (bow,turn,crouch)=living_horizon::statue::stance(frame.pose)?;let p=frame.position;let mut mob=Mob::new_remote(u32::MAX-16,kind,horizon_core::geometry::Vec3::new(p[0],p[1],p[2]),frame.yaw);
    let body=frame.yaw+turn*frame.side;mob.yaw=body;mob.previous_yaw=body;mob.body_yaw=body;mob.previous_body_yaw=body;mob.head_yaw=frame.yaw;mob.previous_head_yaw=frame.yaw;mob.head_pitch=bow;mob.previous_head_pitch=bow;mob.extra.crouching=crouch;mob.age=frame.age;
    mob.skin=Some(["living_horizon:entity/statue/stone","living_horizon:entity/statue/marble","living_horizon:entity/statue/mossy"][look%3].to_owned());mob.slim=false;Some(mob)
}
/// Reuse the game's animated player model and original robe skins for the gathering.
fn sect_players(game:&Game<'_>,scene:&living_horizon::sect::Sect)->Vec<Mob> {
    let Some(kind)=game.res.player_type().clone() else{return Vec::new();};
    let skins=["living_horizon:entity/sect/veil","living_horizon:entity/sect/mask","living_horizon:entity/sect/grin"];
    scene.people.iter().enumerate().filter(|(_,p)|!p.gone).map(|(i,p)|{
        let v=|p:[f64;3]|horizon_core::geometry::Vec3::new(p[0],p[1],p[2]);
        let mut mob=Mob::new_remote(u32::MAX-i as u32,kind.clone(),v(p.position),p.body);
        mob.previous=v(p.previous);mob.yaw=p.body;mob.previous_yaw=p.previous_body;mob.body_yaw=p.body;mob.previous_body_yaw=p.previous_body;mob.head_yaw=p.head;mob.previous_head_yaw=p.previous_head;
        mob.skin=Some(skins[i%skins.len()].to_owned());mob.slim=false;mob.extra.crouching=!p.standing;mob.age=scene.age;
        mob.limb_position=p.walked as f32 * if scene.running {0.28}else{0.16};mob.limb_speed=if p.walked>0 {if scene.running {1.0}else{0.64}}else{0.};mob.previous_limb_speed=mob.limb_speed;mob
    }).collect()
}
fn draw_ghost_villager(game:&Game<'_>,f:living_horizon::ghost_villager::Frame,camera:glam::DVec3,alpha:f64,out:&mut Vec<horizon_client::mesher::Vertex>) {
    use horizon_client::mobs::anim::Poses;let Some(rect)=game.gui.atlas.sprites.get("horizon/white") else{return;};let u=(rect.u0+rect.u1)*0.5;let v=(rect.v0+rect.v1)*0.5;let uv=[u,v,u,v];let shown=living_horizon::ghost_villager::opacity(f.age as f32+alpha as f32,f.leaving,alpha as f32);let opacity=(70.*shown).round() as u32;if opacity==0{return;}
    let p=glam::DVec3::from_array(f.previous).lerp(glam::DVec3::from_array(f.position),alpha)-camera;let reach=f64::from(horizon_client::camera::depth_far(game.terrain_distance(),game.settings.cloud_range))*0.95;let pull=if p.length()>reach {reach/p.length()}else{1.};let yaw=f.previous_yaw+(f.yaw-f.previous_yaw)*alpha as f32;
    let base=glam::Mat4::from_translation((p*pull).as_vec3())*glam::Mat4::from_scale(glam::Vec3::splat(pull as f32))*glam::Mat4::from_rotation_y((-yaw).to_radians());let start=out.len();let posed=game.posed_vertices();game.mark_translucent_entity(start,"livinghorizon:ghost_villager");let mut poses=Poses::pooled();
    let mut draw=|transform:glam::Mat4,lo:[f32;3],hi:[f32;3],rgb:u32,a:u32| {let part=bird_box("ghost_villager",lo.map(|x|x*16.),hi.map(|x|x*16.));poses.reset(&part);let color=(a.min(255)<<24)|((rgb&255)<<16)|(rgb&0xff00)|((rgb>>16)&255);horizon_client::mobs::render::draw(&part,transform,&poses,uv,color,240,0,out);};
    let (robe,head,eyes)=(0xc4d6f2,0xd4e2f8,0x26324a);let stride=if f.walking {((f.walked as f32+0.045*alpha as f32)*5.).sin()*0.09}else{0.};
    draw(base,[-0.24,0.,-0.1+stride],[-0.01,0.36,0.12+stride],robe,opacity);draw(base,[0.01,0.,-0.1-stride],[0.24,0.36,0.12-stride],robe,opacity);draw(base,[-0.25,0.36,-0.1875],[0.25,1.5,0.1875],robe,opacity);
    let head_yaw=f.previous_head+(f.head-f.previous_head)*alpha as f32;let h=base*glam::Mat4::from_translation(glam::Vec3::new(0.,1.5,0.))*glam::Mat4::from_rotation_y((-head_yaw).to_radians());
    draw(h,[-0.25,0.,-0.25],[0.25,0.625,0.25],head,opacity);draw(h,[-0.0625,0.,0.25],[0.0625,0.25,0.375],head,opacity);
    draw(h,[-0.1875,0.28,0.25],[-0.0625,0.35,0.26],eyes,opacity*3);draw(h,[0.0625,0.28,0.25],[0.1875,0.35,0.26],eyes,opacity*3);
    let arms=base*glam::Mat4::from_translation(glam::Vec3::new(0.,1.3125,0.11))*glam::Mat4::from_rotation_x((-43f32).to_radians());
    draw(arms,[-0.25,-0.375,-0.125],[0.25,-0.125,0.125],robe,opacity);draw(arms,[-0.5,-0.375,-0.125],[-0.25,0.125,0.125],robe,opacity);draw(arms,[0.25,-0.375,-0.125],[0.5,0.125,0.125],robe,opacity);game.lit_posed_entity(start..out.len(),posed);
}
fn draw_ghost_boat(game:&Game<'_>,f:living_horizon::ghost_boat::Frame,camera:glam::DVec3,alpha:f64,out:&mut Vec<horizon_client::mesher::Vertex>) {
    use horizon_client::mobs::anim::Poses;let Some(rect)=game.gui.atlas.sprites.get("horizon/white") else{return;};let u=(rect.u0+rect.u1)*0.5;let v=(rect.v0+rect.v1)*0.5;let uv=[u,v,u,v];let shown=living_horizon::ghost_boat::opacity(f.leaving,alpha as f32);if shown<=0.{return;}
    let p=glam::DVec3::from_array(f.previous).lerp(glam::DVec3::from_array(f.position),alpha)-camera;let reach=f64::from(horizon_client::camera::depth_far(game.terrain_distance(),game.settings.cloud_range))*0.95;let pull=if p.length()>reach {reach/p.length()}else{1.};let yaw=f.previous_yaw+(f.yaw-f.previous_yaw)*alpha as f32;let rock=((f.age as f32+alpha as f32)*0.07).sin()*4.;
    let base=glam::Mat4::from_translation((p*pull).as_vec3())*glam::Mat4::from_scale(glam::Vec3::splat(pull as f32))*glam::Mat4::from_rotation_y((-yaw).to_radians())*glam::Mat4::from_rotation_z(rock.to_radians());
    let start=out.len();let posed=game.posed_vertices();game.mark_translucent_entity(start,"livinghorizon:ghost_boat");let mut poses=Poses::pooled();
    let mut draw=|transform:glam::Mat4,lo:[f32;3],hi:[f32;3],color:u32|{let part=bird_box("ghost_boat",lo.map(|x|x*16.),hi.map(|x|x*16.));poses.reset(&part);horizon_client::mobs::render::draw(&part,transform,&poses,uv,color,240,0,out);};
    let hull=((50.*shown).round() as u32)<<24|0x00be9e8c;
    for (lo,hi) in [([-0.62,-0.05,-0.88],[0.62,0.03,0.88]),([-0.62,0.,-0.88],[-0.54,0.42,0.88]),([0.54,0.,-0.88],[0.62,0.42,0.88]),([-0.54,0.,-0.88],[0.54,0.42,-0.8]),([-0.54,0.,0.8],[0.54,0.42,0.88]),([-0.54,0.22,-0.12],[0.54,0.3,0.12])] {draw(base,lo,hi,hull);}
    let ghost=((65.*shown).round() as u32)<<24|0x00f5cdb9;let seat=base*glam::Mat4::from_translation(glam::Vec3::new(0.,-0.45,0.));
    for (lo,hi) in [([-0.25,0.75,-0.125],[0.25,1.5,0.125]),([-0.5,0.78,-0.125],[-0.25,1.5,0.125]),([0.25,0.78,-0.125],[0.5,1.5,0.125])] {draw(seat,lo,hi,ghost);}
    let look=((f.age as f32+alpha as f32)*0.01).sin()*35.;let head=seat*glam::Mat4::from_translation(glam::Vec3::new(0.,1.5,0.))*glam::Mat4::from_rotation_y((-look).to_radians());draw(head,[-0.25,0.,-0.25],[0.25,0.5,0.25],ghost);
    for side in [-1f32,1.] {let leg=seat*glam::Mat4::from_translation(glam::Vec3::new(side*0.125,0.75,0.))*glam::Mat4::from_rotation_x((-90f32).to_radians());draw(leg,[-0.125,-0.75,-0.125],[0.125,0.,0.125],ghost);}
    game.lit_posed_entity(start..out.len(),posed);
}
fn draw_ghost(game:&Game<'_>,f:living_horizon::ghost::Frame,camera:glam::DVec3,alpha:f64,out:&mut Vec<horizon_client::mesher::Vertex>) {
    use horizon_client::mobs::anim::Poses;let Some(rect)=game.gui.atlas.sprites.get("horizon/white") else{return;};let u=(rect.u0+rect.u1)*0.5;let v=(rect.v0+rect.v1)*0.5;let uv=[u,v,u,v];let p=glam::DVec3::from_array(f.previous).lerp(glam::DVec3::from_array(f.position),alpha)-camera;let reach=f64::from(horizon_client::camera::depth_far(game.terrain_distance(),game.settings.cloud_range))*0.95;let pull=if p.length()>reach {reach/p.length()}else{1.};let yaw=f.previous_yaw+(f.yaw-f.previous_yaw)*alpha as f32;let base=glam::Mat4::from_translation((p*pull).as_vec3())*glam::Mat4::from_scale(glam::Vec3::splat(pull as f32))*glam::Mat4::from_rotation_y((-yaw).to_radians());let start=out.len();let posed=game.posed_vertices();game.mark_translucent_entity(start,"livinghorizon:ghost");let mut poses=Poses::pooled();
    let swing=if f.walking {(f.age as f32*0.18).sin()*0.5}else{0.};
    for (lo,hi,pivot,angle) in [([-0.25,0.75,-0.125],[0.25,1.5,0.125],[0.,0.,0.],0.),([-0.25,1.5,-0.25],[0.25,2.,0.25],[0.,0.,0.],0.),([-0.25,0.,-0.125],[0.,0.75,0.125],[-0.125,0.75,0.],swing),([0.,0.,-0.125],[0.25,0.75,0.125],[0.125,0.75,0.],-swing),([-0.5,0.78,-0.125],[-0.25,1.5,0.125],[-0.25,1.5,0.],-swing),([0.25,0.78,-0.125],[0.5,1.5,0.125],[0.25,1.5,0.],swing)] {let part=bird_box("ghost",lo.map(|x|x*16.),hi.map(|x|x*16.));poses.reset(&part);let joint=glam::Vec3::from_array(pivot);let transform=base*glam::Mat4::from_translation(joint)*glam::Mat4::from_rotation_x(angle)*glam::Mat4::from_translation(-joint);horizon_client::mobs::render::draw(&part,transform,&poses,uv,0x41f5cdb9,240,0,out);}
    game.lit_posed_entity(start..out.len(),posed);
}
fn draw_birds(
    game: &Game<'_>,
    state: &State,
    camera: glam::DVec3,
    alpha: f64,
    out: &mut Vec<horizon_client::mesher::Vertex>,
) {
    use horizon_client::mobs::anim::Poses;
    use living_horizon::birds::Species;
    let Some(rect) = game.gui.atlas.sprites.get("horizon/white") else {
        return;
    };
    let u = (rect.u0 + rect.u1) * 0.5;
    let v = (rect.v0 + rect.v1) * 0.5;
    let uv = [u, v, u, v];
    let mut poses = Poses::pooled();
    BIRD_MODELS.with(|models| {
        let pigeons=state.pigeons.figures().map(|f| living_horizon::birds::Bird { id:0,variant:0,position:f.position,previous:f.previous,yaw:f.yaw,span:f.size,wing:if f.perched {80.} else {f.wing},bank:0.,species:Species::Pigeon });
        let gulls=state.gulls.figures().map(|f| living_horizon::birds::Bird { id:0,variant:0,position:f.position,previous:f.previous,yaw:f.yaw,span:f.size,wing:f.wing,bank:f.bank,species:Species::Gull });
        let perchers=state.perchers.figures().map(|f| living_horizon::birds::Bird { id:0,variant:0,position:f.position,previous:f.previous,yaw:f.yaw,span:f.size,wing:f.wing,bank:0.,species:match f.kind {living_horizon::perchers::Kind::Robin=>Species::Robin,living_horizon::perchers::Kind::Tit=>Species::Tit,living_horizon::perchers::Kind::Duck=>Species::Duck} });
        for bird in state.sky.birds().filter(|b| b.species != Species::Parrot).chain(pigeons).chain(gulls).chain(perchers) {
            let p = glam::DVec3::from_array(bird.previous)
                .lerp(glam::DVec3::from_array(bird.position), alpha)
                - camera;
            if p.length_squared() > living_horizon::bird_options().distance.powi(2) {
                continue;
            }
            let model = &models[match bird.species { Species::Starling=>0,Species::Goose=>1,Species::Raptor=>2,Species::Pigeon=>3,Species::Gull=>4,Species::Robin=>5,Species::Tit=>6,Species::Duck=>7,Species::Parrot=>unreachable!() }];
            let model_scale=if bird.species==Species::Raptor {16./26.} else {1.};
            let base = glam::Mat4::from_translation(p.as_vec3())
                * glam::Mat4::from_rotation_y((-bird.yaw).to_radians())
                * glam::Mat4::from_rotation_z(bird.bank.to_radians())
                * glam::Mat4::from_scale(glam::Vec3::splat(bird.span*model_scale));
            let start = out.len();
            let posed = game.posed_vertices();
            game.mark_entity(start, "livinghorizon:bird");
            let color = |rgb: u32| {
                0xff000000 | ((rgb & 0xff) << 16) | (rgb & 0xff00) | ((rgb >> 16) & 0xff)
            };
            for (part, rgb) in &model.body {
                poses.reset(part);
                horizon_client::mobs::render::draw(
                    part,
                    base,
                    &poses,
                    uv,
                    color(*rgb),
                    240,
                    0,
                    out,
                );
            }
            for (part, side, tip, rgb) in &model.wings {
                poses.reset(part);
                let rotate = |at: f32, angle: f32| {
                    glam::Mat4::from_translation(glam::Vec3::new(at / 16., 0., 0.))
                        * glam::Mat4::from_rotation_z(angle)
                        * glam::Mat4::from_translation(glam::Vec3::new(-at / 16., 0., 0.))
                };
                let wing = base
                    * rotate(side * model.hinge, side * bird.wing.to_radians())
                    * rotate(
                        side * tip,
                        if *tip > 0.0 {
                            side * bird.wing.to_radians() * 0.5
                        } else {
                            0.0
                        },
                    );
                horizon_client::mobs::render::draw(
                    part,
                    wing,
                    &poses,
                    uv,
                    color(*rgb),
                    240,
                    0,
                    out,
                );
            }
            game.lit_posed_entity(start..out.len(), posed);
        }
    });
}

fn fish_hook(player: &FarPlayer, tick: u64, alpha: f64) -> Option<glam::DVec3> {
    let fish = player.fishing.as_ref()?;
    if !fish.cast || fish.until == 0 { return None; }
    let y0 = living_horizon::fishing::bobber_y(fish.water[1],tick.saturating_sub(1),fish.bite+1);
    let y1 = living_horizon::fishing::bobber_y(fish.water[1],tick,fish.bite);
    Some(glam::DVec3::new(fish.water[0], y0+(y1-y0)*alpha, fish.water[2]))
}

pub(super) fn fish_lines(game: &Game<'_>, alpha: f64, lines: &mut Vec<horizon_client::gizmos::Line>) {
    STATE.with(|state| {
        let state = state.borrow(); let Some(state) = state.as_ref() else { return };
        let Some((eye,_)) = game.aim() else { return };
        let active = state.last_player_news.is_some_and(|last| state.tick.saturating_sub(last) < 60);
        for player in selected_players(game,state,glam::DVec3::from_array(eye),active) {
            let Some(hook) = fish_hook(player,state.tick,alpha) else { continue };
            let prev=glam::DVec3::from_array(player.motion.previous); let curr=glam::DVec3::from_array(player.motion.position);
            let feet=prev.lerp(curr,alpha);
            let yaw=(player.mob.previous_body_yaw + (player.mob.body_yaw-player.mob.previous_body_yaw)*alpha as f32).to_radians() as f64;
            let (sin,cos)=yaw.sin_cos(); let hand=feet+glam::DVec3::new(-cos*0.35-sin*0.8,1.17,-sin*0.35+cos*0.8);
            let offset=hand-(hook+glam::DVec3::new(0.,0.25,0.));
            let point=|a:f64| hook+glam::DVec3::new(offset.x*a,offset.y*(a*a+a)*0.5+0.25,offset.z*a);
            lines.extend((0..16).map(|i| horizon_client::gizmos::Line { start:point(i as f64/16.).to_array(),end:point((i+1) as f64/16.).to_array(),color:0xff00_0000,width:1.0 }));
        }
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
        let active = state
            .last_player_news
            .is_some_and(|last| state.tick.saturating_sub(last) < 60);
        let players = selected_players(game, state, camera, active);
        if let Some(sprite) = atlas.sprites.get("entity/fishing/fishing_hook").copied() {
            let forward = glam::DVec3::from_array(crate::game::view_vector(game.yaw,game.pitch));
            let right = forward.cross(glam::DVec3::Y).normalize_or_zero();
            let up = right.cross(forward).normalize_or_zero();
            let uv = [[sprite.u0,sprite.v1],[sprite.u1,sprite.v1],[sprite.u1,sprite.v0],[sprite.u0,sprite.v0]];
            for &player in &players {
                let Some(p) = fish_hook(player,state.tick,alpha) else { continue };
                let light=game.world.light(p.x.floor() as i32,p.y.floor() as i32,p.z.floor() as i32);
                let packed=(u32::from(light>>4)*16)|((u32::from(light&15)*16)<<8);
                let corners=[p-right*0.25-up*0.25,p+right*0.25-up*0.25,p+right*0.25+up*0.25,p-right*0.25+up*0.25];
                for (v,uv) in corners.iter().zip(uv) { out.push(horizon_client::mesher::Vertex { normal:[0;4],pos:(*v-camera).as_vec3().to_array(),uv,layer:0,color:0xffff_ffff,light:packed,glint_uv:[0.,0.] }); }
            }
        }
        let mut mount_mobs = Vec::new();
        let mut claimed = HashSet::new();
        for &player in &players {
            let Some(mount) = &player.mount else { continue };
            let MountKind::Mob(template) = &mount.kind else {
                continue;
            };
            if mount
                .vehicle
                .is_some_and(|id| live.contains(&id) || !claimed.insert(id))
            {
                continue;
            }
            let previous = living_horizon::boats::mount_position(
                player.motion.previous,
                mount.seat,
                mount.yaw,
            );
            let position = living_horizon::boats::mount_position(
                player.motion.position,
                mount.seat,
                mount.yaw,
            );
            let distance = (glam::DVec3::from_array(position) - camera).length_squared();
            if !living_horizon::distances::within(distance, living_horizon::distances().players) {
                continue;
            }
            let mut mob = template.clone();
            mob.previous = horizon_core::geometry::Vec3::new(previous[0], previous[1], previous[2]);
            mob.position = horizon_core::geometry::Vec3::new(position[0], position[1], position[2]);
            mob.yaw = mount.yaw;
            mob.previous_yaw = mount.yaw;
            mob.body_yaw = mount.yaw;
            mob.previous_body_yaw = mount.yaw;
            mob.head_yaw = mount.yaw;
            mob.previous_head_yaw = mount.yaw;
            mob.limb_position = player.mob.limb_position;
            mob.limb_speed = player.mob.limb_speed;
            mob.previous_limb_speed = player.mob.previous_limb_speed;
            mount_mobs.push((distance, mob, player.light));
        }
        let mut hidden = live.clone();
        hidden.extend(claimed.iter().copied());
        if active {
            hidden.extend(state.shared.keys().copied());
        }
        let shared = state
            .shared
            .iter()
            .filter(|(id, _)| active && !live.contains(*id) && !claimed.contains(*id))
            .map(|(_, p)| p);
        let mut visible: Vec<_> = shared
            .chain(state.memories.distant(&hidden))
            .filter_map(|picture| {
                let p = picture.mob.position;
                let distance = (glam::DVec3::new(p.x, p.y, p.z) - camera).length_squared();
                (living_horizon::figures().mobs
                    && living_horizon::distances::within(
                        distance,
                        living_horizon::distances().mobs,
                    ))
                .then_some((distance, &picture.mob, picture.light))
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
            if (player && !living_horizon::figures().players)
                || (!player && !living_horizon::figures().mobs)
            {
                continue;
            }
            let edge = (w + h + w) / 3.0 * if player { 10.0 } else { 1.0 };
            let vanilla_range = edge * 64.0 * game.view_scale();
            let limit = if player {
                living_horizon::distances().players
            } else {
                living_horizon::distances().mobs
            };
            if distance >= vanilla_range * vanilla_range
                && living_horizon::distances::within(distance, limit)
            {
                visible.push((distance, mob, game.mob_packed_light(mob, alpha)));
            }
        }
        visible.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        if living_horizon::sky_birds_enabled() {
            draw_birds(game, state, camera, alpha, out);
        }
        if let Some(scene)=state.ufo.as_ref() {draw_saucer(game,scene.animation.frame(),camera,alpha,out);}
        if let Some(pass)=state.pass.as_ref() {draw_saucer(game,pass.frame(),camera,alpha,out);}
        if let Some(ghost)=state.ghost.as_ref() {draw_ghost(game,ghost.frame(),camera,alpha,out);}
        if let Some(boat)=state.ghost_boat.as_ref() {draw_ghost_boat(game,boat.frame(),camera,alpha,out);}
        if let Some(villager)=state.ghost_villager.as_ref() {draw_ghost_villager(game,villager.frame(),camera,alpha,out);}
        if let Some(waver)=state.waver.as_ref() {draw_waver(game,waver.frame(),camera,alpha,out);}
        if let Some(bigfoot)=state.bigfoot.as_ref() {draw_bigfoot(game,bigfoot.frame(),camera,alpha,out);}
        if let Some(lanterns)=state.lanterns.as_ref() {draw_lanterns(game,lanterns,camera,alpha,out);}
        if let Some(sea)=state.sea.as_ref() {draw_sea(game,sea,camera,alpha,out);}
        if let Some(sect)=state.sect.as_ref() {draw_sect_fire(game,sect,camera,out);}
        if let Some(scene)=state.herobrine.as_ref() {draw_herobrine_eyes(game,scene.animation.frame(),camera,alpha,out);}
        draw_boats(game, state, camera, alpha, active, &players, out);
        draw_player_carts(game, camera, alpha, active, &players, out);
        let herobrine_mob=state.herobrine.as_ref().map(|scene| {
            let mut mob=scene.mob.clone();let p=glam::DVec3::new(mob.position.x,mob.position.y,mob.position.z)-camera;
            let reach=f64::from(horizon_client::camera::depth_far(game.terrain_distance(),game.settings.cloud_range))*0.95;
            let pull=if p.length()>reach {reach/p.length()}else{1.};let q=camera+p*pull;
            mob.position=horizon_core::geometry::Vec3::new(q.x,q.y,q.z);mob.previous=mob.position;mob.extra.model_scale=pull as f32;mob
        });
        let sect_mobs=state.sect.as_ref().map(|s|sect_players(game,s)).unwrap_or_default();
        let statue_mob=state.statue.as_ref().and_then(|s|statue_player(game,s.frame(),state.statue_look)).map(|mut mob|{let p=glam::DVec3::new(mob.position.x,mob.position.y,mob.position.z)-camera;let reach=f64::from(horizon_client::camera::depth_far(game.terrain_distance(),game.settings.cloud_range))*0.95;let pull=if p.length()>reach{reach/p.length()}else{1.};let q=camera+p*pull;mob.position=horizon_core::geometry::Vec3::new(q.x,q.y,q.z);mob.previous=mob.position;mob.extra.model_scale=pull as f32;mob});
        let watcher_mob=state.watcher.as_ref().and_then(|s|watcher_player(game,s.frame(),state.watcher_skin)).map(|mut mob|{let p=glam::DVec3::new(mob.position.x,mob.position.y,mob.position.z)-camera;let reach=f64::from(horizon_client::camera::depth_far(game.terrain_distance(),game.settings.cloud_range))*0.95;let pull=if p.length()>reach{reach/p.length()}else{1.};let q=camera+p*pull;mob.position=horizon_core::geometry::Vec3::new(q.x,q.y,q.z);mob.previous=mob.position;mob.extra.model_scale=pull as f32;mob});
        let glider_mob=state.glider.as_ref().map(|scene|{let mut mob=scene.mob.clone();let p=glam::DVec3::new(mob.position.x,mob.position.y,mob.position.z)-camera;let previous=glam::DVec3::new(mob.previous.x,mob.previous.y,mob.previous.z)-camera;let reach=f64::from(horizon_client::camera::depth_far(game.terrain_distance(),game.settings.cloud_range))*0.95;let pull=if p.length()>reach{reach/p.length()}else{1.};let q=camera+p*pull;let old=camera+previous*pull;mob.position=horizon_core::geometry::Vec3::new(q.x,q.y,q.z);mob.previous=horizon_core::geometry::Vec3::new(old.x,old.y,old.z);mob.extra.model_scale=pull as f32;mob});
        let players = players
            .into_iter()
            .map(|picture| (&picture.mob, picture.light));
        for (mob, light) in visible
            .into_iter()
            .take(512)
            .map(|(_, mob, light)| (mob, light))
            .chain(mount_mobs.iter().map(|(_, mob, light)| (mob, *light)))
            .chain(state.bat_mobs.values().filter(|mob| { let p=mob.position; (glam::DVec3::new(p.x,p.y,p.z)-camera).length_squared() <= living_horizon::bird_options().distance.powi(2) }).map(|mob|(mob,240)))
            .chain(state.parrot_mobs.values().filter(|mob| { let p=mob.position; (glam::DVec3::new(p.x,p.y,p.z)-camera).length_squared() <= living_horizon::bird_options().distance.powi(2) }).map(|mob|(mob,240)))
            .chain(state.ufo.as_ref().filter(|s|s.animation.frame().cow_visible).map(|s|(&s.cow,240)))
            .chain(state.lost_pet.as_ref().map(|s|(&s.mob,game.mob_packed_light(&s.mob,alpha))))
            .chain(herobrine_mob.as_ref().map(|mob|(mob,240)))
            .chain(sect_mobs.iter().map(|mob|(mob,240)))
            .chain(statue_mob.as_ref().map(|mob|(mob,240)))
            .chain(watcher_mob.as_ref().map(|mob|(mob,240)))
            .chain(glider_mob.as_ref().map(|mob|(mob,240)))
            .chain(players)
        {
            let start = out.len();
            game.mark_entity(start, &mob.kind.id);
            let posed = game.posed_vertices();
            let worn = game.mob_armor_layers(mob);
            let armor = if &*mob.kind.id == "minecraft:player" {
                game.worn_armor_layers(mob)
            } else {
                Vec::new()
            };
            horizon_client::mobs::render::render_with(
                mob,
                alpha as f32,
                camera,
                &lookup,
                light,
                game.res.mob_data(),
                &worn,
                &armor,
                out,
            );
            game.mob_block_geometry(mob, camera, alpha, light, true, None, out);
            if &*mob.kind.id == "minecraft:player" {
                let chest = mob.extra.slot_id(horizon_items::equipment::CHEST);
                game.player_cape_geometry(mob, chest, camera, alpha as f32, light, out);
                game.player_elytra_geometry(mob, chest, camera, alpha as f32, light, out);
            }
            game.lit_posed_entity(start..out.len(), posed);
        }
    });
}

/// Draw the same selected offline figures as the body pass, at vanilla name-tag range.
pub(super) fn draw_offline_names(game: &mut Game<'_>, camera: glam::DVec3, alpha: f64, out: &mut Vec<horizon_client::mesher::Vertex>, see_through: &mut Vec<horizon_client::mesher::Vertex>) {
    if !living_horizon::offline_names_enabled() || !living_horizon::offline_players_enabled() { return; }
    let labels = STATE.with(|slot| {
        let slot=slot.borrow(); let Some(state)=slot.as_ref() else { return Vec::new() };
        let active=state.last_player_news.is_some_and(|last| state.tick.saturating_sub(last)<60);
        let names:HashMap<*const FarPlayer,&String>=state.offline_players.iter().map(|(name,p)|(p as *const FarPlayer,name)).collect();
        selected_players(game,state,camera,active).into_iter().filter_map(|p| {
            let name = names.get(&(p as *const FarPlayer))?;
            let m=&p.mob;
            let at=glam::DVec3::new(m.previous.x+(m.position.x-m.previous.x)*alpha,
                m.previous.y+(m.position.y-m.previous.y)*alpha+m.name_tag_height()+0.5,
                m.previous.z+(m.position.z-m.previous.z)*alpha);
            ((at-camera).length_squared() <= 64.0*64.0).then(|| ((*name).clone(),at,p.light))
        }).collect::<Vec<_>>()
    });
    for (name,at,light) in labels {
        let tag=horizon_client::lang::get_or("living_horizon.offline.tag","(offline)");
        let text=horizon_client::text::Text::untrusted(&format!("{name} §7{tag}")).resolve_legacy();
        let lines=[(text,0.0)]; let o=at-camera;
        game.mark_entity(out.len(),"minecraft:name_tag");
        let packed=(light & 0xff).max(32) | (((light >> 8) & 0xff).max(32) << 8);
        let patches=game.name_tag_quads(o,&lines,0xff,false,0,packed,0.025,out);
        game.map_patches.extend(patches);
        let patches=game.name_tag_quads(o,&lines,0x7f,true,2,0,0.025,see_through);
        game.map_patches.extend(patches);
    }
}

/// Show the nearest selected offline player under the unobstructed three-block aim ray.
pub(super) fn draw_offline_hud(game: &Game<'_>, batch: &mut horizon_client::hud::HudBatch, hidden: bool) {
    if hidden || game.screen != crate::game::Screen::Playing || game.dialog_open()
        || !living_horizon::offline_players_enabled() || !living_horizon::offline_names_enabled() { return; }
    let Some((eye,direction))=game.aim() else { return };
    let wall=game.clip_ray(eye,direction,3.0).map(|h|(0..3).map(|i|(h.point[i]-eye[i]).powi(2)).sum::<f64>().sqrt()).unwrap_or(3.000001);
    let label=STATE.with(|slot| {
        let slot=slot.borrow(); let state=slot.as_ref()?;
        let active=state.last_player_news.is_some_and(|last|state.tick.saturating_sub(last)<60);
        let selected=selected_players(game,state,glam::DVec3::from_array(eye),active);
        let mut best:Option<(f64,&FarPlayer)>=None;
        for p in selected {
            if p.resting.is_none() { continue; }
            let pose=if p.mob.extra.ints[1]!=0 { living_horizon::aim::Pose::Sleeping }
                else if p.mob.extra.passenger && !p.reported_riding { living_horizon::aim::Pose::Sitting }
                else { living_horizon::aim::Pose::Standing };
            let v=p.mob.position;
            if let Some(distance)=living_horizon::aim::hit(eye,direction,[v.x,v.y,v.z],pose,3.0,wall) {
                if best.is_none_or(|(old,_)|distance<old) { best=Some((distance,p)); }
            }
        }
        let (_,chosen)=best?;
        let name=state.offline_players.iter().find(|(_,p)|std::ptr::eq(*p,chosen))?.0;
        let seen=state.offline_book.visible().into_iter().find(|p|p.name.eq_ignore_ascii_case(name)).map_or(0,|p|p.last_seen);
        use chrono::TimeZone;
        let date=(seen>0).then(||chrono::Local.timestamp_millis_opt(seen).single()).flatten();
        let language=horizon_client::lang::code();
        Some(match date {
            Some(d)=>{
                let format=if language.starts_with("ru_") { "%d.%m.%Y, %H:%M" } else { "%b %-d, %Y, %-I:%M %p" };
                let date=d.format(format).to_string();
                horizon_client::lang::tr("living_horizon.offline.last_seen", &[name, &date])
            },
            None=>horizon_client::lang::tr("living_horizon.offline.unknown", &[name]),
        })
    });
    if let Some(text)=label {
        let atlas=&game.gui.atlas; let width=horizon_client::hud::HudBatch::text_width(atlas,&text);
        batch.text(atlas,&text,(batch.width-width)/2.0,batch.height/2.0+10.0,u32::MAX,true);
    }
}
