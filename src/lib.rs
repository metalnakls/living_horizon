pub mod pigeons;
pub mod calendar;
pub mod ufo;
pub mod saucer_pass;
pub mod daily;
pub mod ghost;
pub mod herobrine;
pub mod waver;
pub mod bigfoot;
pub mod ghost_boat;
pub mod ghost_villager;
pub mod sect;
pub mod statue;
pub mod watcher;
pub mod glider;
pub mod lanterns;
pub mod herd;
pub mod lost_pet;
pub mod sea_creature;
pub mod scene_range;
pub mod perchers;
pub mod gulls;
pub mod bats;
pub mod mounted;
pub mod environment;
pub mod blast;
pub mod chat;
pub mod fishing;
pub mod aim;
pub mod birds;
pub mod boats;
pub mod distances;
pub mod journal;
pub mod memory;
pub mod motion;
pub mod offline_store;
pub mod appearances;
pub mod pages;
pub mod paths;
pub mod player_motion;
pub mod presence;
pub mod protocol;
pub mod resting;
pub mod setting_history;
pub mod snapshot;
pub mod survey;

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;

pub enum Report {
    Mobs(protocol::Mobs),
    Players(protocol::Players),
}

thread_local! {
    static REPORTS: RefCell<VecDeque<Report>> = const { RefCell::new(VecDeque::new()) };
    static ANNOUNCED: Cell<bool> = const { Cell::new(false) };
    static SKY_BIRDS: Cell<bool> = const { Cell::new(true) };
    static EASTER_EGGS: Cell<bool> = const { Cell::new(true) };
    static OFFLINE_PLAYERS: Cell<bool> = const { Cell::new(true) };
    static OFFLINE_NAMES: Cell<bool> = const { Cell::new(true) };
    static OFFLINE_LIFE: Cell<bool> = const { Cell::new(true) };
    static OFFLINE_LIMIT: Cell<usize> = const { Cell::new(256) };
    static OFFLINE_ROAM: Cell<i32> = const { Cell::new(50) };
    static BIRD_OPTIONS: Cell<birds::Options> = Cell::new(birds::Options::default());
    static DISTANCES: Cell<distances::Limits> = Cell::new(distances::Limits::default());
    static FIGURES: Cell<distances::Visibility> = Cell::new(distances::Visibility::default());
}

/// The game's tick bridge drains reports on the same client thread on which
/// `client_packet` fires. The cap bounds retained work from a busy server.
pub fn take_reports() -> Vec<Report> {
    REPORTS.with(|reports| reports.borrow_mut().drain(..).collect())
}

pub fn clear_reports() {
    REPORTS.with(|reports| reports.borrow_mut().clear());
    ANNOUNCED.set(false);
}

pub fn offline_roam() -> i32 {
    OFFLINE_ROAM.get()
}

pub fn offline_limit() -> usize {
    OFFLINE_LIMIT.get()
}

pub fn offline_names_enabled() -> bool { OFFLINE_NAMES.get() }

pub fn offline_life_enabled() -> bool {
    OFFLINE_LIFE.get()
}

pub fn offline_players_enabled() -> bool {
    OFFLINE_PLAYERS.get()
}

pub fn easter_eggs_enabled() -> bool { EASTER_EGGS.get() }

pub fn sky_birds_enabled() -> bool {
    SKY_BIRDS.get()
}

pub fn figures() -> distances::Visibility {
    FIGURES.get()
}
pub fn distances() -> distances::Limits {
    DISTANCES.get()
}
pub fn bird_options() -> birds::Options {
    BIRD_OPTIONS.get()
}
fn sync_settings(host: &dyn mod_api::ClientHost) {
    if let Some(value) = host.setting_f64("offline_roam") {
        if value.is_finite() {
            OFFLINE_ROAM.set((value.round() as i32).clamp(8, 128));
        }
    }
    if let Some(value) = host.setting_bool("offline_names") { OFFLINE_NAMES.set(value); }
    if let Some(value) = host.setting_bool("offline_life") {
        OFFLINE_LIFE.set(value);
    }
    if let Some(value) = host.setting_f64("offline_limit") {
        OFFLINE_LIMIT.set(distances::offline_limit(value));
    }
    if let Some(value) = host.setting_bool("offline_players") {
        OFFLINE_PLAYERS.set(value);
    }
    if let Some(value) = host.setting_bool("easter_eggs") { EASTER_EGGS.set(value); }
    if let Some(value) = host.setting_bool("sky_birds") {
        SKY_BIRDS.set(value);
    }
    let mut options = BIRD_OPTIONS.get();
    if let Some(v) = host.setting_f64("bird_density") {
        options.density = v;
    }
    if let Some(v) = host.setting_f64("bird_distance") {
        options.distance = v;
    }
    if let Some(v) = host.setting_f64("bird_height") {
        options.height = v;
    }
    if let Some(v) = host.setting_f64("bird_size") {
        options.size = v;
    }
    if let Some(v) = host.setting_bool("bird_flocks") { options.flocks = v; }
    if let Some(v) = host.setting_bool("bird_geese") { options.geese = v; }
    if let Some(v) = host.setting_bool("bird_raptors") { options.raptors = v; }
    if let Some(v) = host.setting_bool("bird_bats") { options.bats = v; }
    if let Some(v) = host.setting_bool("bird_parrots") { options.parrots = v; }
    if let Some(v) = host.setting_bool("bird_pigeons") { options.pigeons = v; }
    if let Some(v) = host.setting_bool("bird_gulls") { options.gulls = v; }
    if let Some(v) = host.setting_bool("bird_robins") { options.robins = v; }
    if let Some(v) = host.setting_bool("bird_tits") { options.tits = v; }
    if let Some(v) = host.setting_bool("bird_ducks") { options.ducks = v; }
    BIRD_OPTIONS.set(options);
    let mut limits = DISTANCES.get();
    if let Some(v) = host.setting_f64("mob_distance") {
        limits.mobs = v;
    }
    if let Some(v) = host.setting_f64("entity_distance") {
        limits.entities = v;
    }
    if let Some(v) = host.setting_f64("player_distance") {
        limits.players = v;
    }
    DISTANCES.set(limits);
    let mut figures = FIGURES.get();
    if let Some(v) = host.setting_bool("distant_mobs") {
        figures.mobs = v;
    }
    if let Some(v) = host.setting_bool("distant_entities") {
        figures.entities = v;
    }
    if let Some(v) = host.setting_bool("distant_players") {
        figures.players = v;
    }
    FIGURES.set(figures);
}
#[derive(Default)]
struct LivingHorizon;

#[mod_api::horizon_mod]
impl mod_api::Hooks for LivingHorizon {
    fn register(&self, registrar: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        let _ = registrar.register_setting(mod_api::SettingSpec::toggle("easter_eggs", "living_horizon.setting.easter_eggs", true));
        let _ = registrar.register_setting(
            mod_api::SettingSpec::toggle("sky_birds", "living_horizon.setting.sky_birds", true)
                .tooltip("living_horizon.setting.sky_birds.tooltip"),
        );
        for (key,label) in [
            ("bird_flocks","living_horizon.setting.bird_flocks"),
            ("bird_geese","living_horizon.setting.bird_geese"),
            ("bird_raptors","living_horizon.setting.bird_raptors"),
            ("bird_bats","living_horizon.setting.bird_bats"),
            ("bird_parrots","living_horizon.setting.bird_parrots"),
            ("bird_pigeons","living_horizon.setting.bird_pigeons"),
            ("bird_gulls","living_horizon.setting.bird_gulls"),
            ("bird_robins","living_horizon.setting.bird_robins"),
            ("bird_tits","living_horizon.setting.bird_tits"),
            ("bird_ducks","living_horizon.setting.bird_ducks"),
        ] { let _ = registrar.register_setting(mod_api::SettingSpec::toggle(key,label,true)); }
        for (key, label, min, max, default) in [
            (
                "bird_density",
                "living_horizon.setting.bird_density",
                0.,
                500.,
                100.,
            ),
            (
                "bird_distance",
                "living_horizon.setting.bird_distance",
                100.,
                3000.,
                800.,
            ),
            (
                "bird_height",
                "living_horizon.setting.bird_height",
                0.,
                200.,
                30.,
            ),
            ("bird_size", "living_horizon.setting.bird_size", 1., 6., 1.),
        ] {
            let _ = registrar.register_setting(mod_api::SettingSpec::range(
                key, label, min, max, 1., default,
            ));
        }
        for (key, label, default) in [
            ("mob_distance", "living_horizon.setting.mob_distance", 512.),
            (
                "entity_distance",
                "living_horizon.setting.entity_distance",
                4000.,
            ),
            (
                "player_distance",
                "living_horizon.setting.player_distance",
                4000.,
            ),
        ] {
            let _ = registrar.register_setting(mod_api::SettingSpec::range(
                key, label, 0., 4000., 1., default,
            ));
        }
        let _ = registrar.register_setting(mod_api::SettingSpec::range(
            "offline_roam",
            "living_horizon.setting.offline_roam",
            8.,
            128.,
            1.,
            50.,
        ));
        let _ = registrar.register_setting(
            mod_api::SettingSpec::range(
                "offline_limit",
                "living_horizon.setting.offline_limit",
                0.,
                1001.,
                1.,
                256.,
            )
            .tooltip("living_horizon.setting.offline_limit.tooltip"),
        );
        for (key, label) in [
            ("offline_players", "living_horizon.setting.offline_players"),
            ("offline_life", "living_horizon.setting.offline_life"),
            ("offline_names", "living_horizon.setting.offline_names"),
            ("distant_mobs", "living_horizon.setting.distant_mobs"),
            (
                "distant_entities",
                "living_horizon.setting.distant_entities",
            ),
            ("distant_players", "living_horizon.setting.distant_players"),
        ] {
            let _ = registrar.register_setting(mod_api::SettingSpec::toggle(key, label, true));
        }
    }
    fn setting_changed(
        &self,
        host: &mut dyn mod_api::ClientHost,
        _: &mut mod_api::SettingChangedEvent<'_>,
    ) {
        sync_settings(host);
    }
    fn client_tick_post(
        &self,
        host: &mut dyn mod_api::ClientHost,
        _: &mut mod_api::ClientTickPostEvent,
    ) {
        sync_settings(host);
        if ANNOUNCED.get() || host.local_player().is_none() {
            return;
        }
        // Vanilla plugin-channel registration lets a compatible Java server
        // discover that this client can receive its optional positions stream.
        let channel = b"minecraft:register";
        let mut body = Vec::with_capacity(1 + channel.len() + 23);
        body.push(channel.len() as u8);
        body.extend_from_slice(channel);
        body.extend_from_slice(b"livinghorizon:positions");
        let Ok(id) = mod_api::Identifier::parse("minecraft:custom_payload") else {
            return;
        };
        if host
            .send_packet(mod_api::ServerboundPlayPacket::new(id, body))
            .is_ok()
        {
            ANNOUNCED.set(true);
        }
    }

    fn client_packet(
        &self,
        _: &mut dyn mod_api::ClientHost,
        event: &mut mod_api::ClientPacketEvent<'_>,
    ) {
        let Some(payload) = &event.packet.custom_payload else {
            return;
        };
        if payload.channel != "livinghorizon:positions" {
            return;
        }
        let Some(data) = protocol::payload_message(&payload.data) else {
            return;
        };
        let report = match data.get(8) {
            Some(1) => protocol::decode_mobs(data).map(Report::Mobs),
            Some(0 | 2) => protocol::decode_players(data).map(Report::Players),
            _ => None,
        };
        if let Some(report) = report {
            REPORTS.with(|reports| {
                let mut reports = reports.borrow_mut();
                if reports.len() == 32 {
                    reports.pop_front();
                }
                reports.push_back(report);
            });
        }
    }
}

/// Bounded asynchronous visibility checks supplied by an optional terrain mod.
pub type SightJob = std::thread::JoinHandle<Vec<Option<bool>>>;
pub type SightQuery = fn(&std::path::Path,&str,bool,[f64;3],Vec<[f64;3]>,f64,f64)->Option<SightJob>;
thread_local! { static SIGHT_QUERY: Cell<Option<SightQuery>> = const { Cell::new(None) }; }
pub fn set_sight_query(query:Option<SightQuery>) {SIGHT_QUERY.set(query);}
pub fn distant_sight(root:&std::path::Path,dimension:&str,remote:bool,eye:[f64;3],targets:Vec<[f64;3]>,start:f64,margin:f64)->Option<SightJob> {
    SIGHT_QUERY.get()?(root,dimension,remote,eye,targets,start,margin)
}

/// An exposed liquid surface supplied by a compatible optional terrain mod.
pub type WaterQuery = fn(&std::path::Path,&str,bool,i32,i32)->Option<(u32,i32)>;
thread_local! { static WATER_QUERY: Cell<Option<WaterQuery>> = const { Cell::new(None) }; }
pub fn set_water_query(query:Option<WaterQuery>) {WATER_QUERY.set(query);}
pub fn distant_water(root:&std::path::Path,dimension:&str,remote:bool,x:i32,z:i32)->Option<(u32,i32)> {
    WATER_QUERY.get()?(root,dimension,remote,x,z)
}

/// A water surface and biome from the same exact visited column.
pub type WaterBiomeQuery = fn(&std::path::Path,&str,bool,i32,i32)->Option<(u32,i32,u16)>;
thread_local! { static WATER_BIOME_QUERY: Cell<Option<WaterBiomeQuery>> = const { Cell::new(None) }; }
pub fn set_water_biome_query(query:Option<WaterBiomeQuery>) {WATER_BIOME_QUERY.set(query);}
pub fn distant_water_biome(root:&std::path::Path,dimension:&str,remote:bool,x:i32,z:i32)->Option<(u32,i32,u16)> {
    WATER_BIOME_QUERY.get()?(root,dimension,remote,x,z)
}

/// An exposed full-resolution surface supplied by a compatible optional terrain mod.
pub type SurfaceQuery = fn(&std::path::Path, &str, bool, i32, i32) -> Option<(u32,i32,u16)>;
thread_local! { static SURFACE_QUERY: Cell<Option<SurfaceQuery>> = const { Cell::new(None) }; }
pub fn set_surface_query(query:Option<SurfaceQuery>) {SURFACE_QUERY.set(query);}
pub fn distant_surface(root:&std::path::Path,dimension:&str,remote:bool,x:i32,z:i32)->Option<(u32,i32,u16)> {
    SURFACE_QUERY.get()?(root,dimension,remote,x,z)
}

/// A live terrain provider may be registered by a compatible optional mod.
pub type GroundQuery = fn(&std::path::Path, &str, bool, i32, i32, f64, i32) -> Option<(u32, i32)>;
thread_local! { static GROUND_QUERY: Cell<Option<GroundQuery>> = const { Cell::new(None) }; }
pub fn set_ground_query(query: Option<GroundQuery>) {
    GROUND_QUERY.set(query);
}
pub fn distant_ground(
    root: &std::path::Path,
    dimension: &str,
    remote: bool,
    x: i32,
    z: i32,
    y: f64,
    clearance: i32,
) -> Option<(u32, i32)> {
    GROUND_QUERY.get()?(root, dimension, remote, x, z, y, clearance)
}
