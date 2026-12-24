use cantrip_api::*;
use cantrip_mechanics::{effects, source_is_untapped, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::STEP_BEGAN, triggers::each_players_draw_step),
        effects::that_player_draws_an_additional_card,
        "At the beginning of each player's draw step, if this artifact is untapped, that player draws an additional card.",
    ).condition(source_is_untapped)],
    ..oracle::HOWLING_MINE
};
