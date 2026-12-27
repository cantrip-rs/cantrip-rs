use cantrip_api::*;
use cantrip_mechanics::{counter_unless_pays, effects, targets};
use cantrip_oracle as oracle;

/// "You get {E}{E} (two energy counters), then you may pay any amount of {E}. Counter that spell unless its controller pays {1} for
/// each {E} paid this way." (CR 107.14, 118.12a). With none paid the spell's controller is still asked, for {0} (CR 118.5).
fn get_two_energy_then_counter_unless_they_pay_for_each_paid(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::you_get_energy::<2>(g, item)?;
    let paid = effects::pay_any_energy(g, item)?;
    counter_unless_pays(g, item, 0, generic(paid))?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], get_two_energy_then_counter_unless_they_pay_for_each_paid), ..oracle::AETHER_SPIKE };
