use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature you control. It gains protection from the color of your choice until end of turn."
/// (CR 122.1, 702.16a, 608.2c): the counter first; the color is chosen as the spell resolves.
fn counter_then_protection(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        g.add_counters(creature, CounterKind::PlusOne, 1);
        g.end_sentence();
    }
    effects::target_creature_you_control_gains_protection_from_chosen_color(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], counter_then_protection),
    ..oracle::FEAT_OF_RESISTANCE
};
