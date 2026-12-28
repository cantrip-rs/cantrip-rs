use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::target_player_discards::<1>, "When this creature enters, target opponent discards a card.")
            .targets(&[targets::OPPONENT]),
        triggered(triggers::AN_OPPONENT_DISCARDS_ABOUT_THE_PLAYER, effects::that_player_loses_life::<2>, "Whenever an opponent discards a card, that player loses 2 life."),
    ],
    ..oracle::FELL_SPECTER
};
