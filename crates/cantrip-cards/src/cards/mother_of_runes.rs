use cantrip_api::*;
use cantrip_oracle as oracle;
use cantrip_mechanics::{effects, targets};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::target_creature_you_control_gains_protection_from_chosen_color, "{T}: Target creature you control gains protection from the color of your choice until end of turn.")
        .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::MOTHER_OF_RUNES
};
