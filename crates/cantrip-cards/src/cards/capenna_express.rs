use cantrip_api::*;
use cantrip_mechanics::{crew, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // Any Treasure you control pays for it, tapped or not (CR 701.21a).
        ability(
            sacrifice(1, targets::filters::treasure),
            crew::becomes_a_creature,
            "Sacrifice a Treasure: This Vehicle becomes an artifact creature until end of turn.",
        ),
        crew::crew(3, "Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::CAPENNA_EXPRESS
};
