use cantrip_api::*;
use cantrip_mechanics::{bolster, sacrifice_chosen, targets};
use cantrip_oracle as oracle;

/// "Target player sacrifices an enchantment of their choice. Bolster 1."
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], |g, item| {
        if let Some(player) = targets::player(g, item, 0) {
            sacrifice_chosen(g, player, item.object, 1, |c| c.is(CardType::Enchantment))?;
        }
        bolster::effect::<1>(g, item)
    }),
    ..oracle::ABZAN_ADVANTAGE
};
