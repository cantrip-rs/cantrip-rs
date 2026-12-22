use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Create a 1/1 white Human Soldier creature token" (CR 111.1, 701.7).
fn create_a_human_soldier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::HUMAN_SOLDIER, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, create_a_human_soldier, "When this creature enters, create a 1/1 white Human Soldier creature token."),
    ],
    ..oracle::PROTECTOR_OF_GONDOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
