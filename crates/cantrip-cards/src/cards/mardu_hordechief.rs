use cantrip_api::*;
use cantrip_mechanics::{raid, tokens};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::WARRIOR_WHITE];

/// "Create a 1/1 white Warrior creature token" (CR 111.1): one, under the ability's controller.
fn create_a_warrior(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::WARRIOR_WHITE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[raid::enters(
        create_a_warrior,
        "Raid \u{2014} When this creature enters, if you attacked this turn, create a 1/1 white Warrior creature token.",
    )],
    ..oracle::MARDU_HORDECHIEF
};
