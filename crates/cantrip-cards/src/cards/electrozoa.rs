use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::{THIS_ENTERS, YOUR_FIRST_MAIN_PHASE}};
use cantrip_oracle as oracle;

/// "At the beginning of your first main phase, tap this creature unless you pay {E}." (CR 505.1a, 603.2, 118.12a): the controller
/// pays one energy as the trigger resolves, or the creature is tapped.
fn tap_unless_pay_one_energy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static PAY_QUESTION: Question = Question::new("Pay", "pay {cost}?", "If you don't, tap {subject}", "Pay {cost}", "Don't pay").no_default();
    if !g.may_pay(g.item_asker(item, item.controller), item.object, Cost::pay_energy(1), &PAY_QUESTION)? {
        g.tap(item.object);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::you_get_energy::<2>, "When this creature enters, you get {E}{E} (two energy counters)."),
        triggered(YOUR_FIRST_MAIN_PHASE, tap_unless_pay_one_energy, "At the beginning of your first main phase, tap this creature unless you pay {E}."),
    ],
    ..oracle::ELECTROZOA
};
