use cantrip_api::*;
use cantrip_mechanics::{attach, library, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            library::exile_that_players_top_card_face_down_may_play_it,
            "Whenever equipped creature deals combat damage to a player, look at the top card of their library, then exile it face down. For as long as it remains exiled, you may play it, and mana of any type can be spent to cast that spell.",
        ),
        attach::equip(mana("{1}"), "Equip {1}"),
    ],
    ..oracle::DREAM_THIEFS_BANDANA
};
