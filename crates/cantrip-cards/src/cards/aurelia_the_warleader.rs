use cantrip_api::*;
use cantrip_mechanics::effects::untap_your_creatures_and_add_a_combat_phase;
use cantrip_mechanics::triggers::THIS_ATTACKS_FOR_THE_FIRST_TIME_EACH_TURN;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS_FOR_THE_FIRST_TIME_EACH_TURN,
        untap_your_creatures_and_add_a_combat_phase,
        "Whenever Aurelia attacks for the first time each turn, untap all creatures you control. After this phase, there is an additional combat phase.",
    )],
    ..oracle::AURELIA_THE_WARLEADER
};
