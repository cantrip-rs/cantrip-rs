use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{2}, Sacrifice a creature: Draw a card." (CR 602.2b, 701.21a): the sacrifice is a cost, so the creature is gone before the
/// ability can be responded to; the Soothsayer may sacrifice itself.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(sacrifice(1, targets::filters::creature)),
        |g, item| effects::draw(g, item, 1),
        "{2}, Sacrifice a creature: Draw a card.",
    )],
    ..oracle::THALLID_SOOTHSAYER
};
