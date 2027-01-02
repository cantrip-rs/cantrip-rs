use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

static PAY: Question = Question::new("Pay", "pay {cost}?", "If you do, return target creature card from your graveyard to your hand", "Pay {cost}", "Don't pay");

/// "When you discard this card, you may pay {B}. When you do, ..." (CR 118.12, 603.12)
fn may_pay_black_then_when_you_do(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_pay_then_when_you_do(g, item, &CARD, cost("{B}"), &PAY)
}

/// "Return target creature card from your graveyard to the battlefield. When you discard this card, you may pay {B}. When you
/// do, return target creature card from your graveyard to your hand." (CR 608.2, 701.9a, 113.6k)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], effects::return_first_target_to_battlefield),
    abilities: &[triggered(
        triggers::YOU_DISCARD_THIS,
        may_pay_black_then_when_you_do,
        "When you discard this card, you may pay {B}. When you do, return target creature card from your graveyard to your hand.",
    )
    .functions_in(WHERE_A_DISCARD_ENDS)],
    delayed: &[delayed_trigger(effects::return_first_target_to_hand, "When you do, return target creature card from your graveyard to your hand.")
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::EDGARS_AWAKENING
};
