use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new(
    "Pay",
    "pay {cost} so target player mills a card for each Shrine you control?",
    "When you do, target player mills X cards, where X is the number of Shrines you control",
    "Pay {cost}",
    "Don't pay",
);

/// "Target player mills X cards, where X is the number of Shrines you control." (CR 701.17a, 608.2h): counted as it resolves.
fn mill_a_card_for_each_shrine(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let shrine = g.words(item.object).subtype(Subtype::Shrine);
    let x = permanents_with_subtype_you_control(g, item.controller, shrine) as u32;
    g.mill(player, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        |g, item| effects::may_pay_then_when_you_do(g, item, &CARD, cost("{1}"), &PAY),
        "At the beginning of your end step, you may pay {1}. When you do, target player mills X cards, where X is the number of Shrines you control.",
    )],
    delayed: &[delayed_trigger(mill_a_card_for_each_shrine, "When you do, target player mills X cards, where X is the number of Shrines you control.")
        .targets(&[targets::PLAYER])],
    ..oracle::GO_SHINTAI_OF_LOST_WISDOM
};
