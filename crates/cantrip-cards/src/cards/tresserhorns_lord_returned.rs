use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const PAY_OR_SACRIFICE: Question = Question::new(
    "Pay",
    "sacrifice three creatures, pay 3 life, and have the target opponent draw three cards?",
    "If you don't, sacrifice {subject} if you control it",
    "Do all three",
    "Don't",
)
.no_default();

/// "Sacrifice him unless you sacrifice three creatures, pay 3 life, and have target opponent draw three cards" (CR 118.12a, 119.4): all
/// three or none, so it isn't offered when one can't be done: too few creatures, too little life, or an opponent who can't draw three
/// cards (CR 121.3, 121.2b). The three creatures may include Tresserhorn's Lord.
fn sacrifice_unless_all_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let price = sacrifice(3, targets::filters::creature).and(life(3));
    if !g.cant_draw(opponent, 3) && g.may_pay(g.item_asker(item, item.controller), item.object, price, &PAY_OR_SACRIFICE)? {
        g.draw(opponent, 3);
    } else {
        g.sacrifice(item.controller, &[item.object]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            sacrifice_unless_all_three,
            "When Tresserhorn's Lord enters, sacrifice him unless you sacrifice three creatures, pay 3 life, and have target opponent draw three cards.",
        )
        .targets(&[targets::OPPONENT]),
        triggered(triggers::YOU_SACRIFICE_A_CREATURE, |g, item| effects::draw(g, item, 1), "Whenever you sacrifice a creature, draw a card."),
    ],
    ..oracle::TRESSERHORNS_LORD_RETURNED
};
