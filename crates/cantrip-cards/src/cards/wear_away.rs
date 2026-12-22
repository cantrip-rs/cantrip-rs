use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT], effects::destroy_first_target),
    splice: Some(Splice::onto_arcane(cost("{3}{G}"))),
    ..oracle::WEAR_AWAY
};
