use cantrip_api::*;
use cantrip_mechanics::{devotion, effects, targets, triggers};
use cantrip_oracle as oracle;

/// Thassa is not a creature while her controller's devotion to blue is less than five (CR 700.5), Thassa's own {U} counting toward it.
/// "At the beginning of your upkeep, scry 1" (CR 503.1a, 701.22a).
pub static CARD: CardDef = CardDef {
    statics: &[devotion::not_a_creature_below::<{ 1 << Color::Blue as u8 }, 5>(
        "As long as your devotion to blue is less than five, Thassa isn't a creature. (Each {U} in the mana costs of permanents you control counts toward your devotion to blue.)",
    )],
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::scry_one,
            "At the beginning of your upkeep, scry 1.",
        ),
        ability(cost("{1}{U}"), effects::target_creature_cant_be_blocked_this_turn, "{1}{U}: Target creature you control can't be blocked this turn.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::THASSA_GOD_OF_THE_SEA
};
