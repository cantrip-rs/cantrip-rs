use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Exile target creature or planeswalker. (CR 701.13a, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], effects::exile_first_target),
    ..oracle::FEED_THE_SERPENT
};
