use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target creature spell. Draw a card." (CR 115.1a, 121.1, 701.6): the spell is countered, and you draw,
/// only while it is a legal target as this resolves.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_SPELL], effects::counter_first_target_then_draw),
    ..oracle::EXCLUDE
};
