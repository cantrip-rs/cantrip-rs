use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::ENCHANTMENT_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

/// "Whenever you cast an enchantment spell, draw a card." A cast trigger (CR 601.2i, 603.2): it goes on the stack
/// above the spell, so it resolves first, and it resolves even if that spell is countered (ruling 2021-06-18). The
/// presence is not on the battlefield while it is itself a spell, so its own cast does not trigger it.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(ENCHANTMENT_SPELL_YOU_CAST, |g, item| effects::draw(g, item, 1), "Whenever you cast an enchantment spell, draw a card.")],
    ..oracle::ENCHANTRESSS_PRESENCE
};
