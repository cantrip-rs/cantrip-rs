use cantrip_api::*;
use cantrip_mechanics::{tokens, targets::filters};
use cantrip_oracle as oracle;

/// "Discard a land card: Create a 2/2 green Bear creature token." (CR 602.1, 111.1, 701.9a).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(discard(1, filters::land), |g, item| tokens::create(g, item.controller, &tokens::BEAR, 1).map(drop), "Discard a land card: Create a 2/2 green Bear creature token.")],
    ..oracle::AYULAS_INFLUENCE
};

pub static EXTRA: &[&CardDef] = &[&tokens::BEAR];
