use cantrip_api::*;
use cantrip_mechanics::crew::{becomes_a_creature, crew};
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This Vehicle enters with an oil counter on it" (CR 614.1c, 122.6), however it enters.
    enters: Some(effects::enters_with_counters::<{ CounterKind::Oil as usize }, 1>),
    abilities: &[
        // "Remove an oil counter from this Vehicle: It becomes an artifact creature until end of turn." (CR 122.1, 613.1d): the cost
        // is its own counter, so the Vehicle becomes a creature only while it still has one to remove.
        ability(
            remove_counters(CounterKind::Oil, 1),
            becomes_a_creature,
            "Remove an oil counter from this Vehicle: It becomes an artifact creature until end of turn.",
        ),
        crew(3, "Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::MELDWEB_STRIDER
};
