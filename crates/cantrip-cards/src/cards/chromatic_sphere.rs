use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Add one mana of any color. Draw a card." (CR 608.2c).
fn add_a_mana_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::add_one_mana_of_any_color(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    // Not a mana ability, as its effect moves a card out of a library (CR 605.1a, the 2026 ruling): it uses the stack, can be
    // responded to, and is not activated while a cost is being paid.
    abilities: &[ability(
        cost("{1}, {T}").and(SACRIFICE_THIS),
        add_a_mana_and_draw,
        "{1}, {T}, Sacrifice this artifact: Add one mana of any color. Draw a card. (Activate only as an instant.)",
    )
    .produces_mana()],
    ..oracle::CHROMATIC_SPHERE
};
