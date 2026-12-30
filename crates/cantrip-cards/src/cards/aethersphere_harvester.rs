use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Flying is the printed keyword. Paying {E} is a cost (CR 602.2), and the lifelink lasts to the cleanup step (CR 611.2a). Crew 1 (CR 702.122a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::you_get_energy::<2>, "When this Vehicle enters, you get {E}{E} (two energy counters)."),
        ability(Cost::pay_energy(1), |g, item| effects::this_gains_until_end_of_turn(g, item, Keyword::Lifelink), "Pay {E}: This Vehicle gains lifelink until end of turn."),
        crew(1, "Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::AETHERSPHERE_HARVESTER
};
