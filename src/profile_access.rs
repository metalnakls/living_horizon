//! Read already validated profile texture URLs while the player-info entry exists.
pub(crate) fn textures(
    remote: &super::Remote,
    id: u128,
) -> Option<horizon_client::skins::Textures> {
    remote.skin_textures.get(&id).map(|stored| stored.textures.clone())
}

/// Direct server riding graph, independent of the visible player list.
pub(crate) fn vehicle(remote: &super::Remote, passenger: u32) -> Option<u32> {
    remote.passenger_vehicles.get(&passenger).map(|seat| seat.vehicle)
}

/// A distant report can arrive before a player has been tracked as an entity.
/// Use the tab list's authenticated UUID instead of guessing it from a name.
pub(crate) fn appearance(
    remote: &super::Remote,
    name: &str,
) -> Option<(u128, Option<bool>, Option<bool>)> {
    if remote.peer_skins.is_empty() && remote.peer_armor.is_empty() {
        return None;
    }
    let (&id, _) = remote
        .tab_players
        .iter()
        .find(|(id, player)| player.name.eq_ignore_ascii_case(name)
            && (remote.peer_skins.contains_key(*id) || remote.peer_armor.contains_key(*id)))?;
    let slim = remote.peer_skins.get(&id).map(|(_, slim)| *slim);
    let hidden = remote.peer_armor.get(&id).copied();
    Some((id, slim, hidden))
}

/// Only a registered relay supplies these UUIDs. Ignore offline tab entries,
/// unconfirmed player names, local skins and server-generated test players.
pub(crate) fn remember(remote: &super::Remote, cache: &mut living_horizon::appearances::Cache) {
    for (&id, &hidden) in &remote.peer_armor {
        if id == remote.profile { continue; }
        let Some(peer) = remote.tab_players.get(&id) else { continue };
        let skin = remote.peer_skins.get(&id).map(|(pixels, slim)| (pixels.as_slice(), *slim));
        cache.remember(&peer.name, id, skin, hidden);
    }
}
