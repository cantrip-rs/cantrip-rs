use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets::power_or_last_known, triggers};
use cantrip_oracle as oracle;

/// "You may return another creature you control to its owner's hand, then put a number of +1/+1 counters equal to that creature's
/// power on this creature." (CR 608.2c, 608.2d): nothing is targeted; up to one of the controller's other creatures is chosen as
/// the ability resolves. The counters are that creature's power as it last was on the battlefield (CR 608.2h), none for a power
/// below 0 (CR 107.1b), and none if no creature was returned.
fn may_return_another_creature_for_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let permanents = g.permanents_of(item.controller);
    let rule = select::another_creature_permanents(select::up_to(1));
    let chosen = choose::select(g, item.controller, item.object, Purpose::ReturnToHand, permanents, rule)?;
    g.return_to_hand(&chosen);
    for &creature in chosen.iter() {
        let power = power_or_last_known(g, creature).max(0);
        g.add_counters(item.object, CounterKind::PlusOne, power);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        may_return_another_creature_for_counters,
        "At the beginning of your end step, you may return another creature you control to its owner's hand, then put a number of +1/+1 counters equal to that creature's power on this creature.",
    )],
    ..oracle::FIRST_RESPONDER
};
