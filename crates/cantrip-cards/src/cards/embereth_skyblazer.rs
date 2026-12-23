use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, you may pay {2}{R}. If you do, creatures you control get +X/+0 until end of turn, where X is
/// the number of opponents you have." The payment is asked as the ability resolves (CR 608.2d, 118.12); X is counted then.
fn pay_to_pump_creatures_per_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if g.may_pay(g.item_asker(item, you), item.object, cost("{2}{R}"), &PAY_QUESTION)? {
        let opponents = g.state().opponents(you).count() as i32;
        effects::pump_creatures_you_control(g, item, opponents, 0);
    }
    Ok(())
}

static PAY_QUESTION: Question = Question::new("Pay", "pay {cost}?", "", "Pay {cost}", "Don't pay");

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        pay_to_pump_creatures_per_opponent,
        "Whenever this creature attacks, you may pay {2}{R}. If you do, creatures you control get +X/+0 until end of turn, where X is the number of opponents you have.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_during_your_turn,
        statics::have_flying,
        "During your turn, this creature has flying.",
    )],
    ..oracle::EMBERETH_SKYBLAZER
};
