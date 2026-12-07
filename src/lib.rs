pub mod memory;

#[derive(Default)]
struct LivingHorizon;

#[mod_api::horizon_mod]
impl mod_api::Hooks for LivingHorizon {}
