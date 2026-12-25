use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Prowess" (CR 702.108) and "Whenever you cast a noncreature spell, target creature gains flying until end of turn." (CR 603.2,
/// 608.2b, 611.2a, 702.9b): the target is chosen when the trigger goes on the stack.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::PROWESS,
        triggered(
            triggers::NONCREATURE_SPELL_YOU_CAST,
            effects::first_target_gains_flying,
            "Whenever you cast a noncreature spell, target creature gains flying until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::MISTFIRE_ADEPT
};
