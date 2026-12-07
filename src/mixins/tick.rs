fn tick(game: &mut Game<'_>) {
    crate::game::living_horizon_bridge::observe(game);
}
