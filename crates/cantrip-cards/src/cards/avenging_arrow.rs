use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature that dealt damage this turn." (CR 115.1, 701.8): the damage is read from this turn's history.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_THAT_DEALT_DAMAGE_THIS_TURN], effects::destroy_first_target),
    ..oracle::AVENGING_ARROW
};
