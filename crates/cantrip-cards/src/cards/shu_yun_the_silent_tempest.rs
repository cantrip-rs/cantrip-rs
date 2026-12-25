use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

static PAY_QUESTION: Question = Question::new("Pay", "pay {cost}?", "", "Pay {cost}", "Decline");

/// "You may pay {R/W}{R/W}. If you do, target creature gains double strike until end of turn." (CR 603.2, 118.1, 702.4a, 611.2a):
/// the payment is made as the trigger resolves; the target was chosen when the trigger went on the stack (CR 603.3d), and it gains
/// double strike only if the payment was made.
fn pay_for_double_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{R/W}{R/W}"), &PAY_QUESTION)? {
        effects::target_gains_double_strike(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::PROWESS,
        triggered(triggers::NONCREATURE_SPELL_YOU_CAST, pay_for_double_strike, "Whenever you cast a noncreature spell, you may pay {R/W}{R/W}. If you do, target creature gains double strike until end of turn.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::SHU_YUN_THE_SILENT_TEMPEST
};
