use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

static QUESTION: Question = Question::new("Pay", "pay {cost} to tap and freeze the target permanents?", "", "Pay {cost}", "Decline");

/// "You may pay {8}. If you do, tap up to eight target permanents. Those permanents don't untap during their controllers' next untap
/// steps." (CR 118.12, 608.2b, 502.3): the targets were chosen as the ability went on the stack, and only a payment made taps them.
fn may_pay_eight_to_tap_and_freeze(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{8}"), &QUESTION)? {
        g.end_sentence();
        effects::tap_and_keep_tapped(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        may_pay_eight_to_tap_and_freeze,
        "Whenever Lorthos attacks, you may pay {8}. If you do, tap up to eight target permanents. Those permanents don't untap during their controllers' next untap steps.",
    )
    .targets(&[targets::PERMANENT.between(0, 8)])],
    ..oracle::LORTHOS_THE_TIDEMAKER
};
