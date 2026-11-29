use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::CREATURE_SPELL_YOU_CAST;
use cantrip_oracle as oracle;

/// "Whenever you cast a creature spell, draw a card." A cast trigger (CR 603.2, 601.2i): it goes on the stack above the
/// spell, so it resolves first, and it resolves even if that spell is countered.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(CREATURE_SPELL_YOU_CAST, |g, item| effects::draw(g, item, 1), "Whenever you cast a creature spell, draw a card.")],
    ..oracle::BEAST_WHISPERER
};
