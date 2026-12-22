use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::first_target_gains_flying),
    splice: Some(Splice::onto_arcane(cost("{1}{U}"))),
    ..oracle::LIFTED_BY_CLOUDS
};
