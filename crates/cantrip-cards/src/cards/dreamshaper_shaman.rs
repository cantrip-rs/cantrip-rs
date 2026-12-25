use cantrip_api::*;
use cantrip_mechanics::{library, targets, triggers};
use cantrip_oracle as oracle;

static PAY_AND_SACRIFICE: Question = Question::new("Pay", "pay {cost} and sacrifice a nonland permanent?", "", "Pay {cost}", "Don't pay").no_default();

/// "You may pay {2}{R} and sacrifice a nonland permanent. If you do, reveal cards from the top of your library until you reveal a
/// nonland permanent card. Put that card onto the battlefield and the rest on the bottom of your library in a random order" (CR
/// 118.12, 701.20, 401.4): the payment is asked as the trigger resolves, and the reveal follows only if it was made. With no nonland
/// permanent card in the library every card is revealed and goes to the bottom.
fn pay_and_sacrifice_then_put_a_nonland_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let payment = cost("{2}{R}").and(sacrifice(1, targets::filters::nonland));
    if !g.may_pay(g.item_asker(item, item.controller), item.object, payment, &PAY_AND_SACRIFICE)? {
        return Ok(());
    }
    let (permanent, others) = library::reveal_until(g, item.controller, &|q, card| targets::is_nonland_permanent_card(&q.chars(card)));
    if let Some(card) = permanent {
        g.put_onto_battlefield(card, item.controller, false)?;
    }
    library::rest_to_bottom_in_random_order(g, item.controller, &others);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        pay_and_sacrifice_then_put_a_nonland_permanent,
        "At the beginning of your end step, you may pay {2}{R} and sacrifice a nonland permanent. If you do, reveal cards from the top of your library until you reveal a nonland permanent card. Put that card onto the battlefield and the rest on the bottom of your library in a random order.",
    )],
    ..oracle::DREAMSHAPER_SHAMAN
};
