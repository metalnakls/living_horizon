pub mod birds;
pub mod boats;
pub mod journal;
pub mod memory;
pub mod motion;
pub mod pages;
pub mod paths;
pub mod player_motion;
pub mod protocol;
pub mod snapshot;

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;

pub enum Report {
    Mobs(protocol::Mobs),
    Players(protocol::Players),
}

thread_local! {
    static REPORTS: RefCell<VecDeque<Report>> = const { RefCell::new(VecDeque::new()) };
    static ANNOUNCED: Cell<bool> = const { Cell::new(false) };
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

#[derive(Default)]
struct LivingHorizon;

#[mod_api::horizon_mod]
impl mod_api::Hooks for LivingHorizon {
    fn client_tick_post(
        &self,
        host: &mut dyn mod_api::ClientHost,
        _: &mut mod_api::ClientTickPostEvent,
    ) {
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
