use cantrip_api::*;
use cantrip_mechanics::{effects, targets, untapped_white_creature_you_control};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets_and_gains_first_strike::<1, 0>),
    splice: Some(Splice::onto_arcane(tap_untapped(1, untapped_white_creature_you_control))),
    ..oracle::HUNDRED_TALON_STRIKE
};
