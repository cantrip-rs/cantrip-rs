use cantrip_api::*;
use cantrip_mechanics::{domain::target_creature_gets_per_type, targets, triggers::THIS_BECOMES_TAPPED};
use cantrip_oracle as oracle;

/// "Domain \u{2014} Whenever Radha becomes tapped, another target creature you control gets +X/+X until end of turn, where X is the number of
/// basic land types among lands you control." (CR 603.2, 611.2a, 305.6): X is counted as the trigger resolves, for its controller.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_BECOMES_TAPPED,
        target_creature_gets_per_type::<1, 1>,
        "Domain \u{2014} Whenever Radha becomes tapped, another target creature you control gets +X/+X until end of turn, where X is the number of basic land types among lands you control.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    ..oracle::RADHA_COALITION_WARLORD
};
