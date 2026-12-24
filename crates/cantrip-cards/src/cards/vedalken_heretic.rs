use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals damage to an opponent, you may draw a card" (CR 120.2, 603.2, 121.1): any damage this creature
/// deals to one of its controller's opponents, combat or not (a ruling of 2009-05-01 says so), so the trigger listens for all
/// damage and asks the opponent check of `triggers::this_deals_damage_to_opponent`.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_opponent),
        effects::may_draw_a_card,
        "Whenever this creature deals damage to an opponent, you may draw a card.",
    )],
    ..oracle::VEDALKEN_HERETIC
};
