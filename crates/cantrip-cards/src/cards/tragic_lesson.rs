use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, targets};
use cantrip_oracle as oracle;

static PAY: Question = Question::new("Return", "return {cost}?", "If you don't, discard a card", "Return a land", "Discard a card").no_default();

/// "Draw two cards. Then discard a card unless you return a land you control to its owner's hand." The return is the unless cost
/// (CR 118.12a): a land you control is returned instead of a discard. With no land to return the player is not asked and discards
/// (CR 608.2c, 701.9a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.draw(you, 2);
    if !g.may_pay(g.item_asker(item, you), item.object, Cost::return_to_hand(1, targets::filters::land), &PAY)? {
        discard_chosen(g, you, item.object, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::TRAGIC_LESSON };
