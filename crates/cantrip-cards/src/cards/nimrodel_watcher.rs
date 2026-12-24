use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Whenever you scry, this creature gets +1/+0 until end of turn and can't be blocked this turn. This ability triggers only once
    // each turn." (CR 603.2, 701.22a): the scry is the event, the effect is this creature's own pump and evasion until the end of the
    // turn (CR 611.2a); the once-each-turn limit is `triggers_each_turn(1)`, so a second scry that turn triggers nothing.
    abilities: &[triggered(
        triggers::YOU_SCRY,
        effects::this_gets_and_cant_be_blocked_this_turn::<1, 0>,
        "Whenever you scry, this creature gets +1/+0 until end of turn and can't be blocked this turn. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)],
    ..oracle::NIMRODEL_WATCHER
};
