use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::ENCHANTMENT_SPELL_YOU_CAST;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(ENCHANTMENT_SPELL_YOU_CAST, |g, item| effects::draw(g, item, 1), "Whenever you cast an enchantment spell, draw a card."),
    ],
    ..oracle::ARGOTHIAN_ENCHANTRESS
};
