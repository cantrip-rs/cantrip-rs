use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Creatures with no counters on them get -2/-2 until end of turn" (CR 611.2c, 122.1): the creatures without a counter of any kind as the
/// spell resolves, whoever controls them, and none that enter or lose their counters later.
fn counterless_creatures_get_minus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::pump_creatures_where(g, item.object, |q, id| effects::counters_on(q, id) == 0, -2, -2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], counterless_creatures_get_minus_two),
    ..oracle::HAZARDOUS_CONDITIONS
};
