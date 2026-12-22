use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever Lu Xun deals damage to an opponent, you may draw a card" (CR 603.2, 120.2, 121.1).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_opponent),
        effects::may_draw_a_card,
        "Whenever Lu Xun deals damage to an opponent, you may draw a card.",
    )],
    ..oracle::LU_XUN_SCHOLAR_GENERAL
};
