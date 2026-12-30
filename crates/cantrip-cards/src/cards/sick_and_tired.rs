use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Two target creatures each get -1/-1 until end of turn."
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(2, 2)], effects::targets_get::<-1, -1>),
    ..oracle::SICK_AND_TIRED
};
