use cantrip_api::*;
use cantrip_mechanics::{soulbond, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // Soulbond (CR 702.95a): its two triggered abilities.
    abilities: &soulbond::SOULBOND,
    // "As long as this creature is paired with another creature, both creatures have double strike." (CR 702.95b pairs them; CR 613.1f, layer 6).
    statics: &[static_ability(
        Layer::Ability,
        soulbond::each_of_the_pair,
        statics::have_double_strike,
        "As long as this creature is paired with another creature, both creatures have double strike.",
    )],
    ..oracle::SILVERBLADE_PALADIN
};
