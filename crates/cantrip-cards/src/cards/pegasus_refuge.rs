use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create a 1/1 white Pegasus creature token with flying" (CR 111.1, 111.2): one under the ability's controller.
fn create_a_pegasus(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::PEGASUS, 1)?;
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::PEGASUS];

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(discard_cards(1)),
        create_a_pegasus,
        "{2}, Discard a card: Create a 1/1 white Pegasus creature token with flying.",
    )],
    ..oracle::PEGASUS_REFUGE
};
