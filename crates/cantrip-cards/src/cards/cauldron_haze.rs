use cantrip_api::*;
use cantrip_mechanics::{delayed, persist, targets};
use cantrip_oracle as oracle;

/// "Choose any number of target creatures. Each of those creatures gains persist until end of turn." (CR 115.1d, 611.2a, 702.79a):
/// each target still legal as this resolves (CR 608.2b) gets the card's delayed ability number 0 until the cleanup step. Antler
/// Skulkin gives one creature the same grant; Cauldron of Souls gives it on each activation.
pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::CREATURE.between(0, TargetSpec::ANY_NUMBER)],
        delayed::each_target_gains_its_delayed_ability_until_end_of_turn,
    ),
    // The granted ability (the card's delayed ability 0).
    delayed: &[persist::trigger("Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)")],
    ..oracle::CAULDRON_HAZE
};
