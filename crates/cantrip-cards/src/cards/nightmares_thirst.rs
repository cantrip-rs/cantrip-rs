use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "You gain 1 life. Target creature gets -X/-X until end of turn, where X is the amount of life you gained this turn." The gain comes
/// first, so X counts it with every other gain this turn (CR 608.2c, 608.2h). With its one target illegal the spell does nothing at all, so no
/// life is gained (CR 608.2b).
fn gain_one_then_shrink_for_life_gained(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.gain_life(item.controller, 1);
    g.end_sentence();
    let x = g.history().life_gained(item.controller) as i32;
    pump(g, item.object, creature, -x, -x);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], gain_one_then_shrink_for_life_gained), ..oracle::NIGHTMARES_THIRST };
