use cantrip_api::*;
use cantrip_mechanics::{devoid, effects::gain_control_untap_haste_until_end_of_turn, targets, triggers::CAST_THIS_SPELL};
use cantrip_oracle as oracle;

/// "When you cast this spell, you may pay {1}{C}. If you do, gain control of target creature until end of turn, untap that creature,
/// and it gains haste until end of turn" (CR 603.3d, 118.12, 608.2d, 611.2a, 613.1b, 702.10). The target is chosen as the trigger
/// goes on the stack, before the payment is decided on, and the control change is made only if paid.
fn pay_to_steal_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static QUESTION: Question = Question::new("Pay", "pay {cost} to gain control of target creature until end of turn?", "", "Pay {cost}", "Decline");
    let paid = g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}{C}"), &QUESTION)?;
    if paid {
        gain_control_untap_haste_until_end_of_turn(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        CAST_THIS_SPELL,
        pay_to_steal_creature,
        "When you cast this spell, you may pay {1}{C}. If you do, gain control of target creature until end of turn, untap that creature, and it gains haste until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::ELDRAZI_OBLIGATOR
};
