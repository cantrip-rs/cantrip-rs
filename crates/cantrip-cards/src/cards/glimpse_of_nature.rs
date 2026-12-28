use cantrip_api::*;
use cantrip_mechanics::triggers::CREATURE_SPELL_YOU_CAST;
use cantrip_mechanics::delayed;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], delayed::this_turn_0),
    delayed: &[triggered(CREATURE_SPELL_YOU_CAST, |g, item| cantrip_mechanics::effects::draw(g, item, 1), "Whenever you cast a creature spell this turn, draw a card.")],
    ..oracle::GLIMPSE_OF_NATURE
};
