use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

/// "{1}{R}, {T}: Tahngarth deals damage equal to its power to target creature. That creature deals damage equal to its power to
/// Tahngarth." Each damage is read with the power as it is then (CR 608.2h); an illegal target neither deals nor is dealt
/// (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{R}").and(TAP), fight::this_and_first_target_bite_each_other, "{1}{R}, {T}: Tahngarth deals damage equal to its power to target creature. That creature deals damage equal to its power to Tahngarth.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::TAHNGARTH_TALRUUM_HERO
};
