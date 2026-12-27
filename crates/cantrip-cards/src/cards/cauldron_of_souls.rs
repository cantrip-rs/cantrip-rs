use cantrip_api::*;
use cantrip_mechanics::{delayed, persist, targets};
use cantrip_oracle as oracle;

/// "{T}: Choose any number of target creatures. Each of those creatures gains persist until end of turn." (CR 115.1d, 602.2,
/// 611.2a, 702.79a): each target still legal as this resolves (CR 608.2b) gets the card's delayed ability number 0 until the
/// cleanup step. Each activation is a new grant; the artifact is not a creature, so it has no summoning sickness to wait out.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        delayed::each_target_gains_its_delayed_ability_until_end_of_turn,
        "{T}: Choose any number of target creatures. Each of those creatures gains persist until end of turn.",
    )
    .targets(&[targets::CREATURE.between(0, TargetSpec::ANY_NUMBER)])],
    // The granted ability (the card's delayed ability 0).
    delayed: &[persist::trigger("Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)")],
    ..oracle::CAULDRON_OF_SOULS
};
