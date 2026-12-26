use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Erayo's Essence, the flipped half (CR 710.1b): a legendary enchantment.
pub static FLIPPED: CardDef = CardDef {
    abilities: &[triggered(
        triggers::AN_OPPONENT_CASTS_THEIR_FIRST_SPELL,
        effects::counter_subject_spell,
        "Whenever an opponent casts their first spell each turn, counter that spell.",
    )],
    ..oracle::ERAYOS_ESSENCE
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::FOURTH_SPELL_OF_A_TURN_IS_CAST, effects::flip_self, "Whenever the fourth spell of a turn is cast, flip Erayo.")],
    flip: Some(&FLIPPED),
    ..oracle::ERAYO_SORATAMI_ASCENDANT
};
