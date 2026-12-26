use cantrip_api::*;
use cantrip_mechanics::{devour, fight, targets, triggers};
use cantrip_oracle as oracle;

/// "Devour 3 (As this creature enters, you may sacrifice any number of creatures. It enters with three times that many +1/+1
/// counters on it.)" (CR 702.82a).
///
/// "When this creature enters, it deals X damage divided as you choose among up to X target creatures, where X is its power. Each
/// of those creatures deals damage equal to its power to this creature." X is its power as the trigger goes on the stack (CR 601.2d),
/// so the devoured counters count; each target gets at least 1, so there are never more than X targets.
pub static CARD: CardDef = CardDef {
    enters: Some(devour::creatures::<3>),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        fight::divided_damage_then_each_strikes_back,
        "When this creature enters, it deals X damage divided as you choose among up to X target creatures, where X is its power. Each of those creatures deals damage equal to its power to this creature.",
    )
    .targets(&[TargetSpec { min: 0, max: TargetSpec::ANY_NUMBER, ..targets::CREATURE }])
    .divide(fight::POWER_OF_THIS_DIVIDED)],
    ..oracle::RAVENOUS_GIGANTOTHERIUM
};
