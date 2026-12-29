use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Exile target creature with toughness 4 or greater. (CR 701.13a, 608.2b, 208.1)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_TOUGHNESS_4_OR_GREATER], effects::exile_first_target),
    ..oracle::PILLAR_OF_LIGHT
};
