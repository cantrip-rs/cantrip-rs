use cantrip_api::*;
use cantrip_mechanics::{choose, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "You may discard any number of land cards. Put that many +1/+1 counters on this creature and draw that many cards" (CR 701.9a,
/// 122.1, 121.1): the choice is made as the ability resolves, from the lands in hand then, and zero is allowed; the counters
/// and the draws are both the number actually discarded.
fn discard_any_number_of_lands_for_counters_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let lands: Vec<ObjectId> =
        g.state().zone(Zone::hand(you)).iter().copied().filter(|&id| g.chars(id).is(CardType::Land)).collect();
    let chosen = choose::any_number_of(g, you, item.object, Purpose::Discard, "", lands.clone(), lands)?;
    let n = g.discard_together(&chosen).len() as u32;
    g.add_counters(item.object, CounterKind::PlusOne, n as i32);
    g.draw(you, n);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        discard_any_number_of_lands_for_counters_and_draw,
        "When this creature enters, you may discard any number of land cards. Put that many +1/+1 counters on this creature and draw that many cards.",
    )],
    ..oracle::NANTUKO_CULTIVATOR
};
