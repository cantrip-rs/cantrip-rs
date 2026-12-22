use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<2, 2>),
    splice: Some(Splice::onto_arcane(cost("{G}"))),
    ..oracle::KODAMAS_MIGHT
};
