use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice this creature: Target creature you control gains protection from the color of your choice until end of turn."
/// The sacrifice is the whole cost (CR 118.8, 701.21a) and needs no mana; the target and the color are chosen as the ability
/// goes on the stack and as it resolves (CR 601.2c, 608.2d).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        effects::target_creature_you_control_gains_protection_from_chosen_color,
        "Sacrifice this creature: Target creature you control gains protection from the color of your choice until end of turn.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::BENEVOLENT_BODYGUARD
};
