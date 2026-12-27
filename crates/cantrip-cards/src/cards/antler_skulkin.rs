use cantrip_api::*;
use cantrip_mechanics::{delayed, persist, targets};
use cantrip_oracle as oracle;

/// "{2}: Target white creature gains persist until end of turn." (CR 611.2a, 702.79a): the target white creature of any controller
/// gets the card's delayed ability number 0, persist, until the cleanup step. Rhys, the Evermore prints the same grant as a
/// trigger; Cauldron Haze and Cauldron of Souls grant it to several creatures.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}"),
        delayed::first_target_gains_its_delayed_ability_until_end_of_turn,
        "{2}: Target white creature gains persist until end of turn.",
    )
    .targets(&[targets::creature_of_color::<{ Color::White as u8 }>()])],
    // The granted ability (the card's delayed ability 0).
    delayed: &[persist::trigger("Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)")],
    ..oracle::ANTLER_SKULKIN
};
