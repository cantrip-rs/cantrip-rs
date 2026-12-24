use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}{W}"),
        effects::return_first_target_to_hand,
        "{4}{W}: Return another target creature you control to its owner's hand.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    ..oracle::AEGIS_AUTOMATON
};
