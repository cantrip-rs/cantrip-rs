use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(targets::spell_with_mana_value_at_most::<1>)], effects::counter_first_target),
    ..oracle::MINOR_MISSTEP
};
