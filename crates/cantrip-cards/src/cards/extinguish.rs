use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target sorcery spell." (CR 115.1a, 701.6): a spell on the stack with the card type sorcery.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SORCERY_SPELL], effects::counter_first_target),
    ..oracle::EXTINGUISH
};
