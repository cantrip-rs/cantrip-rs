use cantrip_api::*;
use cantrip_mechanics::{effects::may_draw_then_discard, morph, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, you may draw a card. If you do, discard a card." (CR 118.12):
/// the draw is chosen as the ability resolves, and the discard follows only a draw. Morph {2}{B}{G}{U} (CR 702.37a).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{2}{B}{G}{U}")), "Morph {2}{B}{G}{U}")],
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER,
        may_draw_then_discard,
        "Whenever this creature deals combat damage to a player, you may draw a card. If you do, discard a card.",
    )],
    ..oracle::ABOMINATION_OF_GUDUL
};
