use cantrip_api::*;
use cantrip_mechanics::{effects, targets::filters, your_upkeep};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{B}{B}").and(sacrifice(1, filters::creature)),
        effects::return_this_card_to_battlefield,
        "{3}{B}{B}, Sacrifice a creature: Return this card from your graveyard to the battlefield. Activate only during your upkeep.",
    )
    .condition(your_upkeep)
    .from(ZoneKind::Graveyard)],
    ..oracle::NECROSAVANT
};
