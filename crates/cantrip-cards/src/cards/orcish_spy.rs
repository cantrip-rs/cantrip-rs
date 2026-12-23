use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, library::look_at_target_players_top::<3>, "{T}: Look at the top three cards of target player's library.")
        .targets(&[targets::PLAYER])],
    ..oracle::ORCISH_SPY
};
