use cantrip_api::*;
use cantrip_mechanics::{effects, targets, your_upkeep};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // Trample is restated because a card-level keywords list replaces the JSON one.
    // "This creature doesn't untap during your untap step." (CR 502.3)
    keywords: Keywords::of(&[Keyword::Trample, Keyword::DoesNotUntap]),
    abilities: &[ability(
        sacrifice(1, targets::filters::creature),
        effects::untap_self,
        "Sacrifice a creature: Untap this creature. Activate only during your upkeep.",
    )
    .condition(your_upkeep)],
    ..oracle::BLACK_CARRIAGE
};
