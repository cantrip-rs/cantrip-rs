use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL_WITH_MANA_VALUE_X], effects::counter_first_target),
    late_targets: true,
    ..oracle::SPELL_BLAST
};
