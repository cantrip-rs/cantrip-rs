use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals damage to an opponent, draw a card, then discard a card" (CR 603.2, 120.2, 121.1, 701.9): the
/// draw comes first, so the discard can be of the card just drawn.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_opponent),
        effects::draw_then_discard::<1, 1>,
        "Whenever this creature deals damage to an opponent, draw a card, then discard a card.",
    )],
    ..oracle::LOOTER_IL_KOR
};
