use cantrip_api::*;
use cantrip_mechanics::{effects, paradigm};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::two_plus_one_counters_on_each_creature_you_control),
    paradigm: Some(paradigm::SPELL_ABILITY),
    delayed: &[paradigm::TRIGGER],
    ..oracle::GERMINATION_PRACTICUM
};
