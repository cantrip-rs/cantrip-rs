use cantrip_api::*;
use cantrip_mechanics::statics::players_cant_draw;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Players can't draw cards." (CR 121.1, 101.2)
    cant_draw: &[players_cant_draw],
    // "At the beginning of each player's draw step, that player loses 3 life, searches their library for a card, puts it into
    // their hand, then shuffles." (CR 119.3, 701.23)
    abilities: &[triggered(
        triggers::EACH_PLAYERS_DRAW_STEP,
        library::lose_life_then_tutor_a_card::<3>,
        "At the beginning of each player's draw step, that player loses 3 life, searches their library for a card, puts it into their hand, then shuffles.",
    )],
    ..oracle::MARALEN_OF_THE_MORNSONG
};
