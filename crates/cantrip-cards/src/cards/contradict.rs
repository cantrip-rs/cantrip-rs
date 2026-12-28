use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell. Draw a card." (CR 701.6, 121.1, 608.2b): the spell is countered, and you draw, only while it is a
/// legal target as this resolves.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effects::counter_first_target_then_draw),
    ..oracle::CONTRADICT
};
