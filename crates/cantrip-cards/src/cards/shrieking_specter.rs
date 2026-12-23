use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::defending_player_discards_a_card,
        "Whenever this creature attacks, defending player discards a card.",
    )],
    ..oracle::SHRIEKING_SPECTER
};
