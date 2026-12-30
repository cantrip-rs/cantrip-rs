use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

/// "{T}, Mill a card: Add {C}. (Activate only as an instant. ...)" (CR 605.1a, 701.17a): the mill is part of the cost, so the
/// ability is not a mana ability; it uses the stack and {C} is added when it resolves. Millikin's ruling applies as printed.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(library::mill_cost(1)),
        effects::add_colorless::<1>,
        "{T}, Mill a card: Add {C}. (Activate only as an instant. To mill a card, put the top card of your library into your graveyard.)",
    )
    .produces_mana()],
    ..oracle::DERANGED_ASSISTANT
};
