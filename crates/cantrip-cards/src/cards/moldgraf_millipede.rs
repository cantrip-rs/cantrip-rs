use cantrip_api::*;
use cantrip_mechanics::{creature_cards_in_graveyard, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, mill three cards, then put a +1/+1 counter on this creature for each creature card in your
/// graveyard" (CR 701.17a, 608.2c, 122.1): the count is made after the mill, so a card it mills counts.
fn enters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.mill(item.controller, 3);
    g.end_sentence();
    let amount = creature_cards_in_graveyard(g, item.controller) as i32;
    g.add_counters_together(&[(item.object, CounterKind::PlusOne, amount)]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        enters,
        "When this creature enters, mill three cards, then put a +1/+1 counter on this creature for each creature card in your graveyard.",
    )],
    ..oracle::MOLDGRAF_MILLIPEDE
};
