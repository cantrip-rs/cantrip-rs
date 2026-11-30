use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::MAGECRAFT};
use cantrip_oracle as oracle;

/// "Magecraft — Whenever you cast or copy an instant or sorcery spell, draw a card." (CR 207.2c, 603.2, 121.1)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(MAGECRAFT, |g, item| effects::draw(g, item, 1), "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, draw a card.")],
    ..oracle::ARCHMAGE_EMERITUS
};
