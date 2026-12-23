use cantrip_api::*;
use cantrip_mechanics::{bushido, effects, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("TapCreature", "tap the target creature?", "", "Tap it", "Don't");

/// "You may tap target creature" (CR 603.5): the target was chosen as it triggered; the choice to tap it is made as it resolves.
fn may_tap_the_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    effects::tap_targets(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        bushido::trigger::<1>("Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)"),
        triggered(triggers::THIS_ENTERS, may_tap_the_target, "When this creature enters, you may tap target creature.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::KITSUNE_DAWNBLADE
};
