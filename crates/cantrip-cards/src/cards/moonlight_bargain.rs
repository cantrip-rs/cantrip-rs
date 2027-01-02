use cantrip_api::*;
use cantrip_mechanics::top_of_library;
use cantrip_oracle as oracle;

static PAY_TWO_LIFE_FOR_THIS_CARD: Question =
    Question::new("PayTwoLife", "pay {cost} to put {subject} into your hand?", "If you don't, it goes to your graveyard", "Pay {cost}", "Don't pay")
        .no_default();

/// "Look at the top five cards of your library. For each card, put that card into your graveyard unless you pay 2 life. Then put
/// the rest into your hand" (CR 118.12a, 119.4): all five are looked at before the first is decided (CR 701.20e). Each card is decided in order while it is still on top of the
/// library, so the five are the cards that were there as the spell resolved; a card whose life is not paid goes to the graveyard
/// at once, and the cards kept are put into the hand together once all five are decided.
fn look_at_top_five_pay_life_or_mill(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let top = top_of_library(g, you, 5);
    g.look_at(you, &top);
    g.end_sentence();
    let mut kept = Vec::new();
    for card in top {
        let asker = g.item_asker(item, you);
        if g.may_pay(asker, card, Cost::pay_life(2), &PAY_TWO_LIFE_FOR_THIS_CARD)? {
            kept.push(card);
        } else {
            g.put_into_graveyard(&[card]);
        }
    }
    g.end_sentence();
    g.return_to_hand(&kept);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], look_at_top_five_pay_life_or_mill),
    ..oracle::MOONLIGHT_BARGAIN
};
