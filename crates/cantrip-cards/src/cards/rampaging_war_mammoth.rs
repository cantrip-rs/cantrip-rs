use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// X is the one announced for the cycling cost: the amount `YOU_CYCLE_THIS_CARD` carries, read as the trigger goes on the stack and
/// its targets are chosen (CR 603.3d).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::cycling(mana("{X}{2}{R}"), "Cycling {X}{2}{R} ({X}{2}{R}, Discard this card: Draw a card.)"),
        triggered(triggers::YOU_CYCLE_THIS_CARD, effects::destroy_each_target, "When you cycle this card, destroy up to X target artifacts.")
            .targets(&[targets::ARTIFACT.between(0, TargetSpec::COUNTED)])
            .counted_by_amount(),
    ],
    ..oracle::RAMPAGING_WAR_MAMMOTH
};
