use cantrip_api::*;
use cantrip_mechanics::{dash, effects, targets, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, target creature you control gets +1/+1 until end of turn." The creature may be this one
/// (the rulings). Seedpod Squire prints the trigger; Dash is the keyword's shared ability (CR 702.109).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        effects::target_creature_gets::<1, 1>,
        "Whenever this creature attacks, target creature you control gets +1/+1 until end of turn.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    statics: &[dash::HASTE],
    ways: &[dash::way(mana("{1}{G}"), "Dash {1}{G}")],
    end_step_riders: dash::RIDERS,
    delayed: &[dash::RETURN],
    ..oracle::TREETOP_AMBUSHER
};
