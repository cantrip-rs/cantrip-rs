use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{3}{U}, {T}: Tap target creature." (CR 602.2, 701.26): the creature is tapped as this resolves if still a legal target.
/// "{3}{B}, {T}: Destroy target tapped creature." (CR 602.2, 701.8): a creature tapped when chosen and still tapped on resolution
/// (CR 608.2b); an untapped creature is not a legal target, and one that untapped before resolution is left alone.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{3}{U}").and(TAP), effects::tap_targets, "{3}{U}, {T}: Tap target creature.").targets(&[targets::CREATURE]),
        ability(cost("{3}{B}").and(TAP), effects::destroy_first_target, "{3}{B}, {T}: Destroy target tapped creature.")
            .targets(&[targets::TAPPED_CREATURE]),
    ],
    ..oracle::STALKING_ASSASSIN
};
