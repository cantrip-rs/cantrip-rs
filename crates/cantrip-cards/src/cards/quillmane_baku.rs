use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature with mana value X or less" (CR 115.1, 202.3): X is the ki counters removed, announced before the target is
/// chosen (CR 601.2b-c) and read again as the ability resolves (CR 608.2b).
fn creature_with_mana_value_x_or_less(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && q.chars(id).is(CardType::Creature) && targets::mana_value_is_x_or_less(q, id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::SPIRIT_OR_ARCANE_SPELL_YOU_CAST,
            effects::may_put_a_counter_on_this::<{ CounterKind::Ki as usize }>,
            "Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this creature.",
        ),
        ability(
            cost("{1}").and(TAP).and(remove_any_number_of_counters(CounterKind::Ki)),
            effects::return_first_target_to_hand,
            "{1}, {T}, Remove X ki counters from this creature: Return target creature with mana value X or less to its owner's hand.",
        )
        .targets(&[target(creature_with_mana_value_x_or_less)])
        .targets_after_x(),
    ],
    ..oracle::QUILLMANE_BAKU
};
