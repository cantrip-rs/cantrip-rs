use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::EACH_PLAYERS_UPKEEP, effects::that_player_mills::<1>,
        "At the beginning of each player's upkeep, that player mills a card.")],
    ..oracle::WORRY_BEADS
};
