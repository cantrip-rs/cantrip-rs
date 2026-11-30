use cantrip_api::*;
use cantrip_mechanics::{effects::ping_subject_controller, statics::players_cant_gain_life, triggers::ANOTHER_CREATURE_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    cant_gain_life: &[players_cant_gain_life],
    abilities: &[triggered(ANOTHER_CREATURE_ENTERS, ping_subject_controller::<1>, "Whenever another creature enters, this creature deals 1 damage to that creature's controller.")],
    ..oracle::RAMPAGING_FEROCIDON
};
