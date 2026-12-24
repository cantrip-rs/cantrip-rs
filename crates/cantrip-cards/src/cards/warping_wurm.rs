use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

static PAY: Question = Question::new("Pay", "pay {cost}?", "If you don't, {subject} phases out", "Pay {cost}", "Don't pay").no_default();

/// "This creature phases out unless you pay {2}{G}{U}." (CR 118.12a, 702.26b): asked as the ability resolves; if the cost isn't
/// paid, the Wurm phases out.
fn phase_out_unless_pay(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.may_pay(g.item_asker(item, item.controller), item.object, cost("{2}{G}{U}"), &PAY)? {
        g.phase_out(&[item.object]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, phase_out_unless_pay, "At the beginning of your upkeep, this creature phases out unless you pay {2}{G}{U}."),
        triggered(triggers::THIS_PHASES_IN, effects::plus_one_counter_on_this, "Whenever this creature phases in, put a +1/+1 counter on it."),
    ],
    ..oracle::WARPING_WURM
};
