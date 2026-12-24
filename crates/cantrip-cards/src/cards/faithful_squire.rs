use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, targets, triggers};
use cantrip_oracle as oracle;

/// Kaiso, Memory of Loyalty, the flipped half (CR 710.1b): flying is its keyword; the ability prevents all damage that would be
/// dealt to the target creature this turn (CR 615.1), for one ki counter.
pub static FLIPPED: CardDef = CardDef {
    abilities: &[ability(
        remove_counters(CounterKind::Ki, 1),
        prevention::all_to_target_this_turn,
        "Remove a ki counter from Kaiso: Prevent all damage that would be dealt to target creature this turn.",
    )
    .targets(&[targets::CREATURE])],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent all damage that would be dealt to target creature this turn.")],
    ..oracle::KAISO_MEMORY_OF_LOYALTY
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
    ..oracle::FAITHFUL_SQUIRE
};
