use cantrip_api::*;
use cantrip_mechanics::{effects, targets::filters};
use cantrip_oracle as oracle;

/// "As an additional cost to cast this spell, discard a land card" (CR 601.2b, 118.8): exactly one land card from the hand, paid
/// with the other costs - the spell has left the hand (CR 601.2a) and can't be the card discarded. "Draw two cards" (CR 608.2c).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| effects::draw(g, item, 2)),
    additional_cost: Some(discard(1, filters::land)),
    ..oracle::MAGMATIC_INSIGHT
};
