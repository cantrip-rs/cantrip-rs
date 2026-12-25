use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

// The opponent is chosen as the ability is activated and must still be a legal target as it resolves (CR 115.1, 608.2b); both
// draw in turn order from the active player (CR 121.2c), who is not always the controller.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}").and(TAP), effects::you_and_first_target_player_each_draw::<2>,
        "{1}, {T}: You and target opponent each draw two cards.")
        .targets(&[targets::OPPONENT])],
    ..oracle::COMMANDER_WILLIAM_RIKER
};
