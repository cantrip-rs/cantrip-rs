use cantrip_api::*;
use cantrip_mechanics::{history, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+2 until end of turn. If you cast this spell during your main phase, that creature gets +4/+4 until end
/// of turn instead." (CR 611.2a, 601.2i): whether it was cast then is recorded as it is cast, the same way Careful Consideration does.
fn pump_by_when_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let in_main_phase = history::you_cast_it_and_the_fact_held(g, item.object, item.controller);
    let (power, toughness) = if in_main_phase { (4, 4) } else { (2, 2) };
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    pump(g, item.object, creature, power, toughness);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], pump_by_when_cast),
    cast_fact: Some(history::cast_during_your_main_phase),
    ..oracle::MIGHT_OF_OLD_KROSA
};
