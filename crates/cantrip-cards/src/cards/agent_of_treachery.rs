use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "If you control three or more permanents you don't own" (CR 108.3, 603.4).
fn three_permanents_you_dont_own(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().filter(|&id| q.obj(id).owner != asker.controller).count() >= 3
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::gain_control_of_target, "When this creature enters, gain control of target permanent.")
            .targets(&[targets::PERMANENT]),
        triggered(
            triggers::YOUR_END_STEP,
            |g, item| effects::draw(g, item, 3),
            "At the beginning of your end step, if you control three or more permanents you don't own, draw three cards.",
        )
        .condition(three_permanents_you_dont_own),
    ],
    ..oracle::AGENT_OF_TREACHERY
};
