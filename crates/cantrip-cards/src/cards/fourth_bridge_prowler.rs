use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "GetMinusOneMinusOne",
    "have the targeted creature get -1/-1 until end of turn?",
    "Chosen as the ability resolves",
    "Get -1/-1",
    "Don't",
);

/// "you may have target creature get -1/-1 until end of turn" (CR 611.2a, 608.2b): the target is mandatory and chosen as the
/// trigger goes on the stack; the "may" is asked as it resolves, and if the creature is no longer a legal target nothing is asked.
fn may_have_target_creature_get_minus_one_minus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        effects::target_creature_gets::<-1, -1>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        may_have_target_creature_get_minus_one_minus_one,
        "When this creature enters, you may have target creature get -1/-1 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::FOURTH_BRIDGE_PROWLER
};
