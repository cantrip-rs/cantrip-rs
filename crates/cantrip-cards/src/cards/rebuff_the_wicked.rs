use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL_THAT_TARGETS_A_PERMANENT_YOU_CONTROL], effects::counter_first_target),
    ..oracle::REBUFF_THE_WICKED
};
