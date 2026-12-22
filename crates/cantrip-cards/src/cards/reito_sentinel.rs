use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::target_player_mills::<3>, "When this creature enters, target player mills three cards. (They put the top three cards of their library into their graveyard.)")
            .targets(&[targets::PLAYER]),
        ability(cost("{3}"), library::put_first_target_on_the_bottom, "{3}: Put target card from a graveyard on the bottom of its owner's library.")
            .targets(&[targets::CARD_IN_A_GRAVEYARD]),
    ],
    ..oracle::REITO_SENTINEL
};
