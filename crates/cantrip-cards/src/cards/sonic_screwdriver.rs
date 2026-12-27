use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}: Add one mana of any color." (CR 106.1a, 605.1a): a mana ability.
/// "{1}, {T}: Untap another target artifact." (CR 701.26b): the untap targets another artifact, never this one.
/// "{2}, {T}: Scry 1." (CR 701.22a). "{3}, {T}: Target creature can't be blocked this turn." (CR 509.1b, as Manifold Key).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        ability(cost("{1}, {T}"), effects::untap_targets, "{1}, {T}: Untap another target artifact.").targets(&[targets::OTHER_ARTIFACT]),
        ability(cost("{2}, {T}"), effects::scry_one, "{2}, {T}: Scry 1."),
        ability(
            cost("{3}, {T}"),
            effects::target_creature_cant_be_blocked_this_turn,
            "{3}, {T}: Target creature can't be blocked this turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::SONIC_SCREWDRIVER
};
