use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// Scarmaker, the flipped half (CR 710.1b): "Target creature gains fear until end of turn" (CR 702.36), for one ki counter.
pub static FLIPPED: CardDef = CardDef {
    abilities: &[ability(
        remove_counters(CounterKind::Ki, 1),
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Fear]).0 }>,
        "Remove a ki counter from Scarmaker: Target creature gains fear until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::SCARMAKER
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::SPIRIT_OR_ARCANE_SPELL_YOU_CAST,
            effects::may_put_a_counter_on_this::<{ CounterKind::Ki as usize }>,
            "Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this creature.",
        ),
        triggered(
            triggers::EACH_END_STEP,
            effects::may_flip_this,
            "At the beginning of the end step, if there are two or more ki counters on this creature, you may flip it.",
        )
        .condition(effects::two_or_more_counters_on_this::<{ CounterKind::Ki as usize }>),
    ],
    flip: Some(&FLIPPED),
    ..oracle::HIRED_MUSCLE
};
