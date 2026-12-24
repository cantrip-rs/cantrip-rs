use cantrip_api::*;
use cantrip_mechanics::library::find_to_top;
use cantrip_mechanics::{select, triggers};
use cantrip_oracle as oracle;

const PAY_TWO_LIFE: Question = Question::new(
    "PayLife",
    "pay 2 life to search your library?",
    "Search for a card, then shuffle and put it on top of your library",
    "Pay 2 life",
    "Don't pay",
);

/// "At the beginning of your upkeep, you may pay 2 life. If you do, search your library for a card, then shuffle and put that
/// card on top" (CR 118.12, 701.23): the payment is asked first, and a declined payment searches nothing and shuffles nothing. The
/// card is not revealed.
fn pay_two_life_and_search_for_a_card_to_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, Cost::pay_life(2), &PAY_TWO_LIFE)? {
        find_to_top(g, item.controller, item.object, select::CARD, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        pay_two_life_and_search_for_a_card_to_top,
        "At the beginning of your upkeep, you may pay 2 life. If you do, search your library for a card, then shuffle and put that card on top.",
    )],
    // "You may pay {W}{U}{B}{R}{G} rather than pay this spell's mana cost" (CR 118.9).
    ways: &[way(cost("{W}{U}{B}{R}{G}"), ZoneKind::Hand, "Pay {W}{U}{B}{R}{G}")],
    ..oracle::BRINGER_OF_THE_BLACK_DAWN
};
