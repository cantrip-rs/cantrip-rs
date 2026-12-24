use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Prowess (CR 702.108a): "Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn", the shared trigger.
/// "Whenever this creature deals combat damage to a player, draw a card" (CR 510.2, 603.2, 121.1): a draw that is not optional.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::PROWESS,
        triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER, |g, item| effects::draw(g, item, 1), "Whenever this creature deals combat damage to a player, draw a card."),
    ],
    ..oracle::JHESSIAN_THIEF
};
