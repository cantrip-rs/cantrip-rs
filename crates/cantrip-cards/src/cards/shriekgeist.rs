use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT, effects::that_player_mills::<2>,
        "Whenever this creature deals combat damage to a player, that player mills two cards.")],
    ..oracle::SHRIEKGEIST
};
