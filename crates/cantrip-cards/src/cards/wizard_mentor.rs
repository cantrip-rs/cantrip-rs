use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        effects::return_this_and_first_target_to_hand,
        "{T}: Return this creature and target creature you control to their owner's hand.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::WIZARD_MENTOR
};
