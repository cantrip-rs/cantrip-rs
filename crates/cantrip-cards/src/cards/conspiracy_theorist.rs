use cantrip_api::*;
use cantrip_mechanics::{choose, select, triggers};
use cantrip_oracle as oracle;

const PAY_AND_DISCARD: Question =
    Question::new("PayAndDiscard", "pay {1} and discard a card?", "If you do, draw a card", "Pay {1} and discard", "Don't pay");

/// "You may pay {1} and discard a card. If you do, draw a card." (CR 118.12): both or neither, once, so a player with no card in hand
/// is not asked. Even one who can't draw may pay: the discard itself is worth something here.
fn may_pay_and_discard_to_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if g.may_pay(g.item_asker(item, you), item.object, cost("{1}").and(discard_cards(1)), &PAY_AND_DISCARD)? {
        g.draw(you, 1);
    }
    Ok(())
}

/// "You may exile one of them from your graveyard. If you do, you may cast it this turn." (CR 603.2c, 400.7, 601.3): one of the nonland
/// cards of the discard that are still in the graveyard. To cast only, for its costs and at its usual times (the ruling).
fn may_exile_one_of_them_to_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let there: Vec<ObjectId> = g.state().graveyard_cards(you).filter(|card| g.event_objects(item).contains(card)).collect();
    for card in choose::select(g, you, item.object, Purpose::Exile, there, select::cards(select::up_to(1)))? {
        let exiled = g.exile(card);
        g.allow_play(exiled, you, PlayGrant { expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            may_pay_and_discard_to_draw,
            "Whenever this creature attacks, you may pay {1} and discard a card. If you do, draw a card.",
        ),
        triggered(
            triggers::YOU_DISCARD_A_NONLAND_CARD,
            may_exile_one_of_them_to_cast,
            "Whenever you discard one or more nonland cards, you may exile one of them from your graveyard. If you do, you may cast it this turn.",
        )
        .once_per_batch(),
    ],
    ..oracle::CONSPIRACY_THEORIST
};
