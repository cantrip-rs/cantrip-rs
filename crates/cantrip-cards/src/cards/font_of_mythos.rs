use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_DRAW_STEP,
        effects::that_player_draws::<2>,
        "At the beginning of each player's draw step, that player draws two additional cards.",
    )],
    ..oracle::FONT_OF_MYTHOS
};
