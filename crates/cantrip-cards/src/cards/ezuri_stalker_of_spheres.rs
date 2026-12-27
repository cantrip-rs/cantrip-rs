use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const PAY_TO_PROLIFERATE: Question = Question::new("Pay", "pay {cost} to proliferate twice?", "", "Pay {cost}", "Don't pay");

/// "When Ezuri enters, you may pay {3}. If you do, proliferate twice." The payment is chosen as the ability resolves
/// (CR 118.12, 608.2d); each proliferate is its own choice (CR 701.34a), so the second can choose what the first left.
fn pay_to_proliferate_twice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{3}"), &PAY_TO_PROLIFERATE)? {
        effects::proliferate(g, item)?;
        effects::proliferate(g, item)?;
    }
    Ok(())
}

/// "Whenever you proliferate, draw a card." (CR 603.2, 121.1): one draw for each proliferate, so Ezuri's own two draw two.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            pay_to_proliferate_twice,
            "When Ezuri enters, you may pay {3}. If you do, proliferate twice.",
        ),
        triggered(triggers::YOU_PROLIFERATE, effects::draw_a_card, "Whenever you proliferate, draw a card."),
    ],
    ..oracle::EZURI_STALKER_OF_SPHERES
};
