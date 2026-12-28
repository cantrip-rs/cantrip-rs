use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{2}{B}, Sacrifice a creature: Draw a card." (CR 602.2b, 701.21a): the sacrifice is a cost, paid before the ability is put on
/// the stack; the Soulreaper may sacrifice itself.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{B}").and(sacrifice(1, targets::filters::creature)),
        |g, item| effects::draw(g, item, 1),
        "{2}{B}, Sacrifice a creature: Draw a card.",
    )],
    ..oracle::SOULREAPER_OF_MOGIS
};
