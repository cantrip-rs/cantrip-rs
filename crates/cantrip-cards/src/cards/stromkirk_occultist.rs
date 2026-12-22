use cantrip_api::*;
use cantrip_mechanics::{library, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER,
        library::exile_top_card_play_this_turn,
        "Whenever this creature deals combat damage to a player, exile the top card of your library. Until end of turn, you may play that card.",
    )],
    madness: Some(mana("{1}{R}")),
    ..oracle::STROMKIRK_OCCULTIST
};
