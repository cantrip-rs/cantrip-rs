use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::ARTIFACT_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

/// "Whenever you cast an artifact spell, draw a card." A cast trigger (CR 603.2, 601.2i): it resolves before the spell.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(ARTIFACT_SPELL_YOU_CAST, |g, item| effects::draw(g, item, 1), "Whenever you cast an artifact spell, draw a card.")],
    ..oracle::VEDALKEN_ARCHMAGE
};
