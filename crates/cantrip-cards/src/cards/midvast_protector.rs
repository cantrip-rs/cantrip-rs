use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, target creature you control gains protection from the color of your choice until end of turn."
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::target_creature_you_control_gains_protection_from_chosen_color,
        "When this creature enters, target creature you control gains protection from the color of your choice until end of turn.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::MIDVAST_PROTECTOR
};
