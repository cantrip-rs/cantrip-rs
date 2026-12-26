use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::EXALTED,
        ability(TAP, effects::destroy_first_target, "{T}: Destroy target creature that dealt damage to you this turn.")
            .targets(&[targets::CREATURE_THAT_DEALT_DAMAGE_TO_YOU_THIS_TURN]),
    ],
    ..oracle::GILTSPIRE_AVENGER
};
