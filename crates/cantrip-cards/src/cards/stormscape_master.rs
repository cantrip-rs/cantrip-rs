use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{W}{W}, {T}: Target creature gains protection from the color of your choice until end of turn." (CR 602.1, 702.16a, 611.2a):
/// the target may be any creature, and the color is chosen as the ability resolves (CR 608.2d).
///
/// "{B}{B}, {T}: Target player loses 2 life and you gain 2 life." (CR 119.3): the drain is the existing
/// `target_player_loses_n_life_you_gain_n` of 2.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{W}{W}").and(TAP),
            effects::target_creature_gains_protection_from_chosen_color,
            "{W}{W}, {T}: Target creature gains protection from the color of your choice until end of turn.",
        )
        .targets(&[targets::CREATURE]),
        ability(
            cost("{B}{B}").and(TAP),
            effects::target_player_loses_n_life_you_gain_n::<2>,
            "{B}{B}, {T}: Target player loses 2 life and you gain 2 life.",
        )
        .targets(&[targets::PLAYER]),
    ],
    ..oracle::STORMSCAPE_MASTER
};
