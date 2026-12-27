use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create two 4/4 blue and red Elemental creature tokens" (CR 111.2), both in one event.
fn create_two_elementals(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ELEMENTAL_4_4_BLUE_RED, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_two_elementals),
    // An activated ability that works only from the hand, its discard a cost (CR 113.6j, 602.2b).
    abilities: &[ability(
        cost("{U/R}{U/R}").and(DISCARD_THIS),
        tokens::create_a_treasure,
        "{U/R}{U/R}, Discard this card: Create a Treasure token.",
    )
    .from(ZoneKind::Hand)],
    ..oracle::ELEMENTAL_MASTERPIECE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELEMENTAL_4_4_BLUE_RED, &tokens::TREASURE];
