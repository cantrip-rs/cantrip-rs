use cantrip_api::*;
use cantrip_mechanics::{flashback, targets};
use cantrip_oracle as oracle;

/// "Exile target nonlegendary creature, then return it to the battlefield under its owner's control. If it entered under your
/// control, put a +1/+1 counter on it. Otherwise, tap it." The counter or the tap goes on each card that came
/// back: a merged permanent returns as several (CR 731.3c).
fn hallowed_respite(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let mut returned = cantrip_mechanics::exile_and_return_objects(g, &[creature])?;
    returned.retain(|&new| g.is_on_battlefield(new));
    let (yours, others): (Vec<ObjectId>, Vec<ObjectId>) = returned.into_iter().partition(|&new| g.controller(new) == item.controller);
    g.add_counters_together(&yours.into_iter().map(|new| (new, CounterKind::PlusOne, 1)).collect::<Vec<_>>());
    g.tap_together(&others);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLEGENDARY_CREATURE], hallowed_respite),
    ways: &[flashback::way(cost("{1}{W}{U}"), "Flashback {1}{W}{U}")],
    ..oracle::HALLOWED_RESPITE
};
