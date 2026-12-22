use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
        when(EventMask::STEP_BEGAN, triggers::each_players_draw_step),
        effects::that_player_draws_an_additional_card,
        "At the beginning of each player's draw step, that player draws an additional card.",
    ),
    ],
    ..oracle::KAMI_OF_THE_CRESCENT_MOON
};
