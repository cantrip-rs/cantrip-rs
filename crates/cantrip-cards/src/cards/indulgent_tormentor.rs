use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const PAY_OR_DRAW: Question = Question::new("Pay", "pay {cost}?", "If you neither sacrifice a creature nor pay 3 life, the ability's controller draws a card", "Pay {cost}", "Don't pay").no_default();

/// "At the beginning of your upkeep, draw a card unless target opponent sacrifices a creature of their choice or pays 3 life."
/// (CR 608.2c, 608.2d, 118.12a, 701.21a): the target opponent first decides whether to sacrifice a creature, and only if they
/// don't whether to pay 3 life; if they do neither, the ability's controller draws. With the target gone the ability does
/// nothing, so nothing is drawn (CR 608.2b).
fn draw_unless_target_opponent_sacrifices_or_pays(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = item.target(0).player() else { return Ok(()) };
    let asker = g.item_asker(item, opponent);
    if g.may_pay(asker, item.object, sacrifice(1, targets::filters::creature), &PAY_OR_DRAW)? {
        return Ok(());
    }
    if g.may_pay(asker, item.object, life(3), &PAY_OR_DRAW)? {
        return Ok(());
    }
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        draw_unless_target_opponent_sacrifices_or_pays,
        "At the beginning of your upkeep, draw a card unless target opponent sacrifices a creature of their choice or pays 3 life.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::INDULGENT_TORMENTOR
};
