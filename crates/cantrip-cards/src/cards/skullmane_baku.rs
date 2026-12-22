use cantrip_api::*;
use cantrip_mechanics::{effects, pump, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature gets -X/-X until end of turn" (CR 611.2a, 107.3a): X is the ki counters removed.
fn shrink(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        let x = item.x as i32;
        pump(g, item.object, creature, -x, -x);
    }
    Ok(())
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
            shrink,
            "{1}, {T}, Remove X ki counters from this creature: Target creature gets -X/-X until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::SKULLMANE_BAKU
};
