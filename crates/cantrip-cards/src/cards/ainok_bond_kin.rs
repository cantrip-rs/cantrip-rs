use cantrip_api::*;
use cantrip_mechanics::outlast;
use cantrip_mechanics::statics::{have_first_strike, your_creatures_with_plus_one_counters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[outlast::ability("{1}{W}", "Outlast {1}{W} ({1}{W}, {T}: Put a +1/+1 counter on this creature. Outlast only as a sorcery.)")],
    statics: &[static_ability(
        Layer::Ability,
        your_creatures_with_plus_one_counters,
        have_first_strike,
        "Each creature you control with a +1/+1 counter on it has first strike.",
    )],
    ..oracle::AINOK_BOND_KIN
};
