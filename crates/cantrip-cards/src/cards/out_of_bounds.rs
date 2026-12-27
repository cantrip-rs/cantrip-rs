use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell" (CR 701.6a, 115.1): only a spell on the stack can be targeted, and a spell that is countered does not resolve.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effects::counter_first_target),
    ..oracle::OUT_OF_BOUNDS
};
