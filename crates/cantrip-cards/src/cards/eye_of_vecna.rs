use cantrip_api::*;
use cantrip_mechanics::triggers::{THIS_ENTERS, YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "You draw a card and you lose 2 life." (CR 121.1, 119.3): the controller draws, then loses the life, which is lost even
/// from an empty library (CR 121.4).
fn draw_a_card_and_lose_2_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 1);
    g.lose_life(item.controller, 2);
    Ok(())
}

/// "At the beginning of your upkeep, you may pay {2}. If you do, you draw a card and you lose 2 life." (CR 503.1a, 118.12)
fn may_pay_2_to_draw_and_lose_2(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static QUESTION: Question = Question::new("Pay", "pay {cost} to draw a card and lose 2 life?", "", "Pay {cost}", "Don't pay");
    if g.may_pay(g.item_asker(item, item.controller), item.object, Cost::mana(mana("{2}")), &QUESTION)? {
        draw_a_card_and_lose_2_life(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, draw_a_card_and_lose_2_life, "When Eye of Vecna enters, you draw a card and you lose 2 life."),
        triggered(
            YOUR_UPKEEP,
            may_pay_2_to_draw_and_lose_2,
            "At the beginning of your upkeep, you may pay {2}. If you do, you draw a card and you lose 2 life.",
        ),
    ],
    ..oracle::EYE_OF_VECNA
};
