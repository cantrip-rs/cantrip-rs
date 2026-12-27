use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Two target players each draw a card." (CR 115.3: two different players): `effects::target_players_each_draw`.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER.between(2, 2)], effects::target_players_each_draw::<1>),
    ..oracle::HUDDLE_UP
};
