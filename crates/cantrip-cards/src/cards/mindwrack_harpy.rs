use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Flying. "At the beginning of combat on your turn, each player mills three cards." (CR 507.1, 701.17a): each player mills from their own library.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::BEGINNING_OF_YOUR_COMBAT, effects::each_player_mills::<3>,
        "At the beginning of combat on your turn, each player mills three cards.")],
    ..oracle::MINDWRACK_HARPY
};
