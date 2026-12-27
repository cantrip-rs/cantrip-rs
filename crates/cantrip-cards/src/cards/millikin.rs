use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // Not a mana ability, as its cost moves a card out of a library (CR 605.1a, and Millikin's ruling): it uses the stack, can be
    // responded to, and is not activated while a cost is being paid.
    abilities: &[ability(TAP.and(library::mill_cost(1)), effects::add_colorless::<1>, "{T}, Mill a card: Add {C}. (Activate only as an instant.)")
        .produces_mana()],
    ..oracle::MILLIKIN
};
