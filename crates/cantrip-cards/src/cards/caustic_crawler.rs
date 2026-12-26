use cantrip_api::*;
use cantrip_mechanics::effects::{self, ask_may};
use cantrip_mechanics::{targets, triggers::LANDFALL};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("GetMinusOneMinusOne", "have the targeted creature get -1/-1 until end of turn?", "Chosen as the ability resolves", "Get -1/-1", "Don't");

/// "you may have target creature get -1/-1 until end of turn" (CR 611.2a, 608.2b): the target is chosen as the trigger goes on the
/// stack, and the "may" is asked as it resolves. If the creature is no longer a legal target nothing is asked.
fn may_have_target_creature_get_minus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        effects::target_creature_gets::<-1, -1>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        LANDFALL,
        may_have_target_creature_get_minus_one,
        "Landfall \u{2014} Whenever a land you control enters, you may have target creature get -1/-1 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::CAUSTIC_CRAWLER
};
