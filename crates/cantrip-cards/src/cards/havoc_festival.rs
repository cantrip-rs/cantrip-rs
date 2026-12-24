use cantrip_api::*;
use cantrip_mechanics::{effects, statics::players_cant_gain_life, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_UPKEEP,
        effects::subject_player_loses_half_their_life,
        "At the beginning of each player's upkeep, that player loses half their life, rounded up.",
    )],
    cant_gain_life: &[players_cant_gain_life],
    ..oracle::HAVOC_FESTIVAL
};
