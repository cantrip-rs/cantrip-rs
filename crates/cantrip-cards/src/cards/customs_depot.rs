use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const PAY_ONE_TO_LOOT: Question = Question::new("Draw", "pay {1} to draw a card, then discard a card?", "", "Pay {1}", "Don't pay");

/// "Whenever you cast a creature spell, you may pay {1}. If you do, draw a card, then discard a card." (CR 608.2d, 118.12,
/// 121.1, 701.9): the controller is asked whether to pay {1} as the ability resolves; only if they do, they draw, then discard.
fn pay_1_to_draw_then_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY_ONE_TO_LOOT)? {
        effects::loot(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_SPELL_YOU_CAST,
        pay_1_to_draw_then_discard,
        "Whenever you cast a creature spell, you may pay {1}. If you do, draw a card, then discard a card.",
    )],
    ..oracle::CUSTOMS_DEPOT
};
