use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 2/2 green Elemental creature token" (CR 111.1): one, under the control of the trigger's controller.
fn create_a_2_2_elemental(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_sized(g, item.object, item.controller, &tokens::ELEMENTAL_X_X_GREEN, (2, 2), 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::LANDFALL,
        create_a_2_2_elemental,
        "Landfall \u{2014} Whenever a land you control enters, create a 2/2 green Elemental creature token.",
    )],
    ..oracle::ZENDIKARS_ROIL
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELEMENTAL_X_X_GREEN];
