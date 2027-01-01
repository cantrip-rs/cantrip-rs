use cantrip_api::*;
use cantrip_mechanics::{choose, select, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new(
    "PayPurgatory", "pay {4} and 2 life to return a card exiled with Purgatory?", "", "Pay", "Don't pay",
);

/// "Exile that card" (CR 400.7, 607.2a): the creature's card, where it is found in the graveyard it went to. It is linked to
/// Purgatory, so it is one of the cards exiled with it.
fn exile_that_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let cards = g.found_all_after_move(creature);
    if cards.is_empty() {
        return Ok(());
    }
    let linked = g.linked(item);
    g.exile_with(&cards, linked, false);
    Ok(())
}

/// "You may pay {4} and 2 life. If you do, return a card exiled with this enchantment to the battlefield" (CR 118.12,
/// 400.7): the payment is asked whether or not a card is exiled with it. The card is one the ability's controller chooses, and it
/// enters under their control, whoever owns it (CR 110.2a, the ruling).
fn pay_and_return_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if !g.may_pay(g.item_asker(item, you), item.object, cost("{4}").and(life(2)), &PAY)? {
        return Ok(());
    }
    let among = g.exiled_with(g.linked(item));
    if among.is_empty() {
        return Ok(());
    }
    let chosen = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, among, select::cards(select::exactly(1)))?;
    let Some(&card) = chosen.first() else { return Ok(()) };
    g.put_all_onto_battlefield(&[(card, you)])?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::NONTOKEN_CREATURE_PUT_INTO_YOUR_GRAVEYARD_FROM_THE_BATTLEFIELD,
            exile_that_card,
            "Whenever a nontoken creature is put into your graveyard from the battlefield, exile that card.",
        ),
        triggered(
            triggers::YOUR_UPKEEP,
            pay_and_return_a_card,
            "At the beginning of your upkeep, you may pay {4} and 2 life. If you do, return a card exiled with this enchantment to the battlefield.",
        ),
    ],
    ..oracle::PURGATORY
};
