use cantrip_api::*;
use cantrip_mechanics::{effects, freerunning, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], effects::return_first_target_to_battlefield),
    ways: &[freerunning::way(mana("{1}{B}"), "Freerunning {1}{B}")],
    ..oracle::RESTART_SEQUENCE
};
