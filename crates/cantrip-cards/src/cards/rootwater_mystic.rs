use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{U}"), library::look_at_target_players_top::<1>, "{1}{U}: Look at the top card of target player's library.")
        .targets(&[targets::PLAYER])],
    ..oracle::ROOTWATER_MYSTIC
};
