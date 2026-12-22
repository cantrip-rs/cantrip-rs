use cantrip_api::*;
use cantrip_mechanics::{effects, pump, triggers};
use cantrip_oracle as oracle;

/// "For each counter removed, this creature gets +2/+0 until end of turn" (CR 611.2a, 107.3a).
fn sharpen(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    pump(g, item.object, item.object, 2 * item.x as i32, 0);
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
            cost("{1}").and(remove_any_number_of_counters(CounterKind::Ki)),
            sharpen,
            "{1}, Remove X ki counters from this creature: For each counter removed, this creature gets +2/+0 until end of turn.",
        ),
    ],
    ..oracle::BLADEMANE_BAKU
};
