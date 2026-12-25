use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a player plays a land" (CR 305.1, 603.2): a land put onto the battlefield by an effect is not played (CR 305.4). The
/// player who played it draws, whoever controls this artifact.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::A_PLAYER_PLAYS_A_LAND,
        effects::that_player_draws_an_additional_card,
        "Whenever a player plays a land, that player draws a card.",
    )],
    ..oracle::HORN_OF_GREED
};
