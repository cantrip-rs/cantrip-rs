use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, if you control an Island, you may draw a card." (CR 510.2, 603.2,
/// 121.1): the shared "may draw a card" with the intervening "if" (CR 603.4) as its condition. The condition is asked as the
/// creature deals combat damage to a player and again as the trigger resolves; `you_control_a` reads "Island" through the
/// creature's words (CR 612), and only an Island the controller controls counts.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        effects::may_draw_a_card,
        "Whenever this creature deals combat damage to a player, if you control an Island, you may draw a card.",
    )
    .condition(statics::you_control_a::<{ lands::sub(Subtype::Island) }>)],
    ..oracle::SHORELINE_SALVAGER
};
