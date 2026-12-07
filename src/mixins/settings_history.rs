fn settings_history(game: &Game<'_>, mod_id: &str, key: &str, value: &str) -> bool {
    if mod_id != "living_horizon" || living_horizon::setting_history::default_for(key).is_none() {
        return mod_settings::store(&game.native_data_dir(mod_id), mod_id, key, value);
    }
    let directory = game.native_data_dir(mod_id);
    let current = directory.join(key);
    let Some(game_dir) = current
        .parent()
        .and_then(|p| p.parent())
        .and_then(|p| p.parent())
        .and_then(|p| p.parent())
    else {
        return false;
    };
    let history = game_dir
        .join("horizon-mod-data/living_horizon/settings")
        .join(format!("{key}.lhjournal"));
    if let Err(error) = living_horizon::setting_history::protect(&current, &history, key, value) {
        eprintln!("Living Horizon: could not preserve setting history: {error}");
        return false;
    }
    if !mod_settings::store(&directory, mod_id, key, value) {
        return false;
    }
    if let Err(error) = living_horizon::setting_history::verify(&current, &history, value) {
        eprintln!("Living Horizon: could not verify setting history: {error}");
        return false;
    }
    true
}
