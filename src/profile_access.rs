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
