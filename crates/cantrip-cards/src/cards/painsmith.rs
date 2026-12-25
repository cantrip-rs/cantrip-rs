use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "GetPlusTwoPlusZeroAndDeathtouch",
    "have the targeted creature get +2/+0 and gain deathtouch until end of turn?",
    "Chosen as the ability resolves",
    "Get +2/+0",
    "Don't",
);

/// "Whenever you cast an artifact spell, you may have target creature get +2/+0 and gain deathtouch until end of turn." (CR 603.2,
/// 603.5, 611.2a): the target is chosen as the trigger goes on the stack and the "may" is asked as it resolves; only an accepted "may"
/// gives the pump and the deathtouch. If the target is no longer legal the ability does not resolve, so nothing is asked (CR 608.2b).
fn may_have_target_creature_get_plus_two_and_gain_deathtouch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        effects::target_creature_gets_and_gains_deathtouch::<2, 0>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ARTIFACT_SPELL_YOU_CAST,
        may_have_target_creature_get_plus_two_and_gain_deathtouch,
        "Whenever you cast an artifact spell, you may have target creature get +2/+0 and gain deathtouch until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::PAINSMITH
};
