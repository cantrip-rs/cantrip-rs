use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ATTACKS, |g, item| effects::scry(g, item, 1), "Whenever this creature attacks, scry 1."),
        triggered(
            when_asked(EventMask::SCRIED, triggers::you_scry_looking_at),
            effects::tap_targets,
            "Whenever you scry, tap up to X target nonland permanents, where X is the number of cards looked at while scrying this way.",
        )
        .targets(&[targets::NONLAND_PERMANENT.between(0, TargetSpec::COUNTED)])
        .counted_by_amount(),
    ],
    ..oracle::ELVISH_MARINER
};
