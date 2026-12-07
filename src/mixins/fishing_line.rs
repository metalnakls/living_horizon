fn fishing_line(game: &Game<'_>, alpha: f64, lines: &mut Vec<horizon_client::gizmos::Line>) {
    crate::game::living_horizon_bridge::fish_lines(game, alpha, lines);
}
