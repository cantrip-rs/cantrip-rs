use cantrip_api::*;
use cantrip_mechanics::{choose, extort, select, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, pay any amount of life. Target opponent reveals that many cards from their hand. You choose one of
/// them and exile it." (CR 118.1, 119.4, 701.20a, 608.2b): the target is checked first, and if it is no longer legal nothing is paid.
/// The controller chooses the amount as this resolves (the rulings), no more than their life total (CR 119.4), and 0 when that is
/// below 0 or can't change (CR 119.4b, 119.8). The opponent chooses which cards to reveal, all of them when the hand holds no more
/// than that many. Paying 0 does nothing further.
fn pay_life_and_exile_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let payer = item.controller;
    let most = g.payable_resolution_life(payer);
    let paid = choose::number(g, payer, item.object, 0, most, "Pay life")?;
    if paid == 0 {
        return Ok(());
    }
    g.pay_life(payer, paid);
    let hand = g.state().zone(Zone::hand(opponent)).to_vec();
    let revealed = choose::select(g, opponent, item.object, Purpose::Reveal, hand, Selection::new(select::as_many_as_can(paid)))?;
    g.reveal(opponent, &revealed);
    let chosen = choose::select(g, payer, item.object, Purpose::Exile, revealed, Selection::new(select::exactly(1)))?;
    g.exile_all(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        extort::EXTORT,
        triggered(
            triggers::THIS_ENTERS,
            pay_life_and_exile_one,
            "When this creature enters, pay any amount of life. Target opponent reveals that many cards from their hand. You choose one of them and exile it.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::VIZKOPA_CONFESSOR
};
