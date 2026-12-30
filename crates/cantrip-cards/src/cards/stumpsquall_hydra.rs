use cantrip_api::*;
use cantrip_mechanics::{counters, triggers};
use cantrip_oracle as oracle;

/// "Distribute X +1/+1 counters among it and any number of commanders" (CR 107.1c, 608.2d): X is the value announced as this creature was
/// cast (CR 107.3), read off the permanent it became. Any number of commanders on the battlefield, whoever controls them, may get
/// counters with it; the controller may give none (the Stumpsquall Hydra ruling).
fn distribute_x_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = u32::from(g.obj(item.object).x);
    let battlefield: Vec<ObjectId> = g.state().battlefield().to_vec();
    let mut among = vec![item.object];
    among.extend(battlefield.into_iter().filter(|&id| id != item.object && g.obj(id).commander));
    let puts = counters::choose_shares_among_any_number(g, item.controller, item.object, &among, CounterKind::PlusOne, x)?;
    g.add_counters_together(&puts);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, distribute_x_counters, "When this creature enters, distribute X +1/+1 counters among it and any number of commanders.")],
    ..oracle::STUMPSQUALL_HYDRA
};
