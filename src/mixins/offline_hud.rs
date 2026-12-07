fn offline_hud(game: &Game<'_>, batch: &mut horizon_client::hud::HudBatch, gui_hidden: bool) {
    crate::game::living_horizon_bridge::draw_offline_hud(game, batch, gui_hidden);
}
