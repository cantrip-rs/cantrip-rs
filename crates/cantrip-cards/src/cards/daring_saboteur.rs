use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "{2}{U}: This creature can't be blocked this turn" (CR 611.2a): the shared activated ability; its effect lasts until end of turn.
/// "Whenever this creature deals combat damage to a player, you may draw a card. If you do, discard a card" (CR 510.2, 603.2,
/// 118.12, 121.1, 701.9): the shared loot.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{U}"), effects::this_cant_be_blocked_this_turn, "{2}{U}: This creature can't be blocked this turn."),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            effects::may_draw_then_discard,
            "Whenever this creature deals combat damage to a player, you may draw a card. If you do, discard a card.",
        ),
    ],
    ..oracle::DARING_SABOTEUR
};
