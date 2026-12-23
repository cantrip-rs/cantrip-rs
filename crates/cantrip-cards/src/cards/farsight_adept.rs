use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "You and target opponent each draw a card", in turn order from the active player (CR 121.2c). With the target illegal the
/// trigger does nothing, so the controller draws nothing either (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        |g, item| {
            effects::you_and_target_player_each_draw(g, item, 0, 1);
            Ok(())
        },
        "When this creature enters, you and target opponent each draw a card.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::FARSIGHT_ADEPT
};
