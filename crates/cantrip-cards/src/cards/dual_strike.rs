use cantrip_api::*;
use cantrip_mechanics::{copy, delayed, foretell, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], delayed::watch_for_the_next::<0>),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{R}")),
    delayed: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_an_instant_or_sorcery_with_mana_value_at_most::<4>),
        copy::copy_the_cast_spell,
        "When you next cast an instant or sorcery spell with mana value 4 or less this turn, copy that spell. You may choose new targets for the copy.",
    )],
    ..oracle::DUAL_STRIKE
};
