use cantrip_api::*;
use cantrip_mechanics::{effects, emerge, targets, triggers::CAST_THIS_SPELL};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[emerge::way(mana("{5}{U}"), targets::filters::creature, "Emerge {5}{U}")],
    abilities: &[triggered(CAST_THIS_SPELL, |g, item| effects::draw(g, item, 1), "When you cast this spell, draw a card.")],
    ..oracle::WRETCHED_GRYFF
};
