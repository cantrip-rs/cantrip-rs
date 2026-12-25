use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, each opponent discards a card. For each opponent who can't, put two +1/+1 counters on this
/// creature." (CR 701.9a, 122.1): the opponents who could not discard are judged before the discards, and all the counters are put
/// on it together.
fn each_opponent_discards_and_counters_for_each_who_cant(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cant = effects::each_opponent_discards_a_card_and_those_who_cant(g, item)?;
    if !cant.is_empty() {
        g.add_counters(item.object, CounterKind::PlusOne, 2 * cant.len() as i32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, each_opponent_discards_and_counters_for_each_who_cant, "When this creature enters, each opponent discards a card. For each opponent who can't, put two +1/+1 counters on this creature.")],
    ..oracle::SKULLSLITHER_WORM
};
