use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_spell_about_it),
        effects::damage_first_target_equal_to_the_spells_mana_value,
        "Whenever an opponent casts a spell, Kaervek deals damage equal to that spell's mana value to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::KAERVEK_THE_MERCILESS
};
