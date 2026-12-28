use cantrip_api::*;
use cantrip_mechanics::{effects, tokens::{self, HUMAN}, triggers};
use cantrip_oracle as oracle;

/// "Exile this creature: Create a 1/1 white Human creature token." The exile is the cost (CR 602.2, 111.4), so the creature is
/// already in exile when the token is made for its controller.
fn make_a_human(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &HUMAN, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::scry_one, "When this creature enters, scry 1."),
        ability(EXILE_THIS, make_a_human, "Exile this creature: Create a 1/1 white Human creature token."),
    ],
    ..oracle::INQUISITIVE_PUPPET
};

pub static EXTRA: &[&CardDef] = &[&HUMAN];
