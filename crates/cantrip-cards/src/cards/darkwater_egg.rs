use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Add {U}{B}. Draw a card." (CR 608.2c).
fn add_two_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::add_one_each_of_two_kinds::<{ Mana::U as u8 }, { Mana::B as u8 }>(g, item)?;
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    // Not a mana ability, as its effect moves a card out of a library (CR 605.1a; the Egg's 2008 ruling is older than that rule, and
    // Chromatic Sphere's of 2026 follows it): it uses the stack, can be responded to, and is not activated while a cost is being paid.
    abilities: &[ability(
        cost("{2}, {T}").and(SACRIFICE_THIS),
        add_two_and_draw,
        "{2}, {T}, Sacrifice this artifact: Add {U}{B}. Draw a card. (Activate only as an instant.)",
    )
    .produces_mana()],
    ..oracle::DARKWATER_EGG
};
