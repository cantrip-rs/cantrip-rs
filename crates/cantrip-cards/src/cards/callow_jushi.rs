use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// Jaraku the Interloper, the flipped half (CR 710.1b): "Counter target spell unless its controller pays {2}" (CR 608.2d, 118.12).
pub static FLIPPED: CardDef = CardDef {
    abilities: &[ability(
        remove_counters(CounterKind::Ki, 1),
        effects::counter_first_target_unless_pays::<2>,
        "Remove a ki counter from Jaraku: Counter target spell unless its controller pays {2}.",
    )
    .targets(&[targets::SPELL])],
    ..oracle::JARAKU_THE_INTERLOPER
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
    ..oracle::CALLOW_JUSHI
};
