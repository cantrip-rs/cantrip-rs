use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this Vehicle enters, draw a card" (CR 603.6a, 121.1). Toxic 2 is the printed keyword. Crew 3 (CR 702.122a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::draw_a_card, "When this Vehicle enters, draw a card."),
        crew(3, "Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::RIBSKIFF
};
