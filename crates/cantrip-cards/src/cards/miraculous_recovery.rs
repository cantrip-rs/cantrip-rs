use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to the battlefield. Put a +1/+1 counter on it" (CR 608.2c, 400.7): it enters
/// without the counter, which goes on it as the second instruction (the ruling of 2018-12-07).
fn return_it_and_put_a_counter_on_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let returned = g.put_onto_battlefield(card, item.controller, false)?;
    g.end_sentence();
    if g.is_on_battlefield(returned) {
        g.add_counters(returned, CounterKind::PlusOne, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], return_it_and_put_a_counter_on_it),
    ..oracle::MIRACULOUS_RECOVERY
};
