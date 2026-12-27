fn remove_mobs(
    game: &crate::game::Game<'_>,
    packet: &horizon_protocol::packets::play::Clientbound,
) {
    if let horizon_protocol::packets::play::Clientbound::RemoveEntities(removal) = packet {
        crate::game::living_horizon_bridge::removing(game, &removal.ids);
    }
}
