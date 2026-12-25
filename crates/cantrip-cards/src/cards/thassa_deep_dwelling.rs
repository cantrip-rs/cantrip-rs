use cantrip_api::*;
use cantrip_mechanics::{devotion, effects, exile_and_return_target_0_under_your_control, targets, triggers};
use cantrip_oracle as oracle;

/// Thassa is not a creature while her controller's devotion to blue is less than five (CR 700.5), Thassa's own {U} counting toward it.
pub static CARD: CardDef = CardDef {
    statics: &[devotion::not_a_creature_below::<{ 1 << Color::Blue as u8 }, 5>(
        "As long as your devotion to blue is less than five, Thassa isn't a creature.",
    )],
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            exile_and_return_target_0_under_your_control,
            "At the beginning of your end step, exile up to one other target creature you control, then return that card to the battlefield under your control.",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL.optional()]),
        ability(cost("{3}{U}"), effects::tap_targets, "{3}{U}: Tap another target creature.")
            .targets(&[targets::OTHER_CREATURE]),
    ],
    ..oracle::THASSA_DEEP_DWELLING
};
