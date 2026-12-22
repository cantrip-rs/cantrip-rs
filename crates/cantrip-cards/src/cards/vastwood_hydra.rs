use cantrip_api::*;
use cantrip_mechanics::effects::{self, ask_may};
use cantrip_mechanics::{counters, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "You may distribute a number of +1/+1 counters equal to the number of +1/+1 counters on this creature among any number of
/// creatures you control" (CR 603.10a, 608.2d, 608.2h): the counters it had as it last was on the battlefield. Nothing is targeted:
/// as the ability resolves its controller chooses whether to, and then where each counter goes (its rulings), and they are all put
/// at once (CR 122.6). Nothing is asked if it had none or its controller controls no creature.
fn may_distribute_its_plus_one_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = g.obj(item.object).counters(CounterKind::PlusOne);
    let creatures: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    if n == 0 || creatures.is_empty() {
        return Ok(());
    }
    if ask_may(g, item.controller, item.object, Purpose::PutCounters(CounterKind::PlusOne, u8::try_from(n).unwrap_or(u8::MAX)))? {
        let puts = counters::choose_shares(g, item.controller, item.object, &creatures, CounterKind::PlusOne, n as u32)?;
        g.add_counters_together(&puts);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    abilities: &[triggered(
        THIS_DIES,
        may_distribute_its_plus_one_counters,
        "When this creature dies, you may distribute a number of +1/+1 counters equal to the number of +1/+1 counters on this creature among any number of creatures you control.",
    )],
    ..oracle::VASTWOOD_HYDRA
};
