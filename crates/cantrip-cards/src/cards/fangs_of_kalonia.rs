use cantrip_api::*;
use cantrip_mechanics::{double, effects, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature you control, then double the number of +1/+1 counters on each creature that had a +1/+1
/// counter put on it this way" (CR 122.1, 701.10e). Overloaded (CR 702.96a), each creature you control gets one, all at once, and
/// then each that did has its counters doubled, those it had before among them.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if item.way == WAY_OVERLOAD {
        let creatures = effects::counters_on_creatures_you_control(g, item.controller, CounterKind::PlusOne, 1);
        g.end_sentence();
        double::counters(g, &creatures, CounterKind::PlusOne);
        Ok(())
    } else {
        effects::plus_one_counter_on_target_then_double(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], effect),
    overload: Some(mana("{4}{G}{G}")),
    ..oracle::FANGS_OF_KALONIA
};
