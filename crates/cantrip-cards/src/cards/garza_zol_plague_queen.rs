use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::CREATURE_DEALT_DAMAGE_BY_THIS_DIES,
            effects::plus_one_counter_on_this,
            "Whenever a creature dealt damage by Garza Zol this turn dies, put a +1/+1 counter on Garza Zol.",
        ),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            effects::may_draw_a_card,
            "Whenever Garza Zol deals combat damage to a player, you may draw a card.",
        ),
    ],
    ..oracle::GARZA_ZOL_PLAGUE_QUEEN
};
