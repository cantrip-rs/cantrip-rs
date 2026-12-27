use cantrip_api::*;
use cantrip_mechanics::{effects, pump, targets};
use cantrip_oracle as oracle;

/// "You get {E}{E} (two energy counters), then you may pay any amount of {E}. The creature gets -1/-1 until end of turn for each {E}
/// paid this way." (CR 107.14, 608.2d, 611.2a).
fn get_two_energy_then_shrink_for_each_paid(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::you_get_energy::<2>(g, item)?;
    let paid = effects::pay_any_energy(g, item)? as i32;
    pump(g, item.object, creature, -paid, -paid);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], get_two_energy_then_shrink_for_each_paid), ..oracle::DIE_YOUNG };
