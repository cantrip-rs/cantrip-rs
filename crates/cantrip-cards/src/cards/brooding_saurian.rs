use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_END_STEP,
        effects::each_player_gains_control_of_the_nontoken_permanents_they_own,
        "At the beginning of each end step, each player gains control of all nontoken permanents they own.",
    )],
    ..oracle::BROODING_SAURIAN
};
