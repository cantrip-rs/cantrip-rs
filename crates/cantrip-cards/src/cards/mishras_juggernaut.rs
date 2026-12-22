use cantrip_api::*;
use cantrip_mechanics::statics::{attacks_each_combat_if_able, itself};
use cantrip_mechanics::unearth;
use cantrip_oracle as oracle;

/// Trample is a core keyword. "This creature attacks each combat if able" (CR 508.1d) applies to itself.
pub static CARD: CardDef = CardDef {
    abilities: &[unearth::ability(mana("{5}{R}"), "Unearth {5}{R}")],
    statics: &[static_ability(Layer::Ability, itself, attacks_each_combat_if_able, "This creature attacks each combat if able.")],
    delayed: &[unearth::EXILE],
    ..oracle::MISHRAS_JUGGERNAUT
};
