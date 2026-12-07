fn strike(game: &Game<'_>, button: winit::event::MouseButton) {
    if button == winit::event::MouseButton::Left {
        crate::game::living_horizon_bridge::click(game);
    }
}
