use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature you control gains protection from the color of your choice until end of turn."
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], effects::target_creature_you_control_gains_protection_from_chosen_color),
    rebound: true,
    ..oracle::EMERGE_UNSCATHED
};
