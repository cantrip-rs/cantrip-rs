use cantrip_api::*;
use cantrip_mechanics::{outlast, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[outlast::ability("{W}", "Outlast {W} ({W}, {T}: Put a +1/+1 counter on this creature. Outlast only as a sorcery.)")],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_with_plus_one_counters,
        statics::have_lifelink,
        "Each creature you control with a +1/+1 counter on it has lifelink.",
    )],
    ..oracle::ABZAN_BATTLE_PRIEST
};
