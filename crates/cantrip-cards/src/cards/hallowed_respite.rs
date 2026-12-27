use cantrip_api::*;
use cantrip_mechanics::{flashback, targets};
use cantrip_oracle as oracle;

/// "Exile target nonlegendary creature, then return it to the battlefield under its owner's control. If it entered under your
/// control, put a +1/+1 counter on it. Otherwise, tap it." The counter or the tap goes on each new object that came back.
fn hallowed_respite(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    // One creature goes in, so at most one object comes back: there is no loop to make simultaneous.
    let returned = cantrip_mechanics::exile_and_return_objects(g, &[creature])?;
    if let Some(&new) = returned.first() {
        if g.controller(new) == item.controller {
            g.add_counters(new, CounterKind::PlusOne, 1);
        } else {
            g.tap(new);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLEGENDARY_CREATURE], hallowed_respite),
    ways: &[flashback::way(cost("{1}{W}{U}"), "Flashback {1}{W}{U}")],
    ..oracle::HALLOWED_RESPITE
};
