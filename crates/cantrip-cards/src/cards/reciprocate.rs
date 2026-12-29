use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Exile target creature that dealt damage to you this turn. (CR 701.13a, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_THAT_DEALT_DAMAGE_TO_YOU_THIS_TURN], effects::exile_first_target),
    ..oracle::RECIPROCATE
};
