use cantrip_api::*;
use cantrip_mechanics::{creature_cards_in_graveyard, triggers};
use cantrip_oracle as oracle;

/// "Mill three cards. Then put X +1/+1 counters on Siegfried, where X is twice the number of creature cards in your graveyard."
/// (CR 701.17a, 608.2h, 122.1): counted once, after the mill.
fn mill_then_put_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.mill(item.controller, 3);
    g.end_sentence();
    let x = 2 * creature_cards_in_graveyard(g, item.controller) as i32;
    g.add_counters(item.object, CounterKind::PlusOne, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        mill_then_put_counters,
        "When Siegfried enters, mill three cards. Then put X +1/+1 counters on Siegfried, where X is twice the number of creature cards in your graveyard.",
    )],
    ..oracle::SIEGFRIED_FAMED_SWORDSMAN
};
