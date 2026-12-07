fn offline_names(game: &mut Game<'_>, camera: glam::DVec3, alpha: f64, out: &mut Vec<horizon_client::mesher::Vertex>, see_through: &mut Vec<horizon_client::mesher::Vertex>) {
    crate::game::living_horizon_bridge::draw_offline_names(game, camera, alpha, out, see_through);
}
