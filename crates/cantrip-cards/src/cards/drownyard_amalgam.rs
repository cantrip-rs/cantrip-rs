use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::target_player_mills::<3>, "When this creature enters, target player mills three cards.")
            .targets(&[targets::PLAYER]),
        ability(cost("{2}{U}"), effects::this_cant_be_blocked_this_turn, "{2}{U}: This creature can't be blocked this turn."),
    ],
    ..oracle::DROWNYARD_AMALGAM
};
