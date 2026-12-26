use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers::LANDFALL};
use cantrip_oracle as oracle;

/// "Pay eight {E}: Create a 6/6 colorless Beast artifact creature token." (CR 107.14, 111.4)
fn make_a_beast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::BEAST_6_6_COLORLESS_ARTIFACT, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(LANDFALL, effects::you_get_energy::<1>, "Landfall \u{2014} Whenever a land you control enters, you get {E} (an energy counter)."),
        ability(Cost::pay_energy(8), make_a_beast, "Pay eight {E}: Create a 6/6 colorless Beast artifact creature token."),
    ],
    ..oracle::ARCHITECT_OF_THE_UNTAMED
};

pub static EXTRA: &[&CardDef] = &[&tokens::BEAST_6_6_COLORLESS_ARTIFACT];
