use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::return_first_target_to_hand),
    splice: Some(Splice::onto_arcane(cost("{3}{U}"))),
    ..oracle::CONSUMING_VORTEX
};
